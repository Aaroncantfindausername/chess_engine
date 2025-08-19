use std::{
    collections::HashMap,
    iter::Sum,
    ops::{Add, Neg, Sub},
};

use crate::chess_board::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Score(isize);
impl Add for Score {
    type Output = Score;
    fn add(self, rhs: Self) -> Self::Output {
        Score(self.0 + rhs.0)
    }
}
impl Sub for Score {
    type Output = Score;
    fn sub(self, rhs: Self) -> Self::Output {
        Score(self.0 - rhs.0)
    }
}

impl Sum for Score {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Score(0), |x, acc| x + acc)
    }
}

impl Neg for Score {
    type Output = Score;
    fn neg(self) -> Self::Output {
        Score(-self.0)
    }
}

impl Score {
    pub fn new(val: isize) -> Score {
        Score(val)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TTNodeType {
    Lower,
    Upper,
    Exact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TranspositionInfo {
    depth: usize,
    score: Score,
    node_type: TTNodeType,
    best_move: Option<LegalMove>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engine {
    transposition_table: HashMap<u64, TranspositionInfo>,
}

impl Engine {
    fn new() -> Self {
        Self {
            transposition_table: HashMap::with_capacity(1 << 22), // ~ 4 million entries
        }
    }

    fn get_tt_entry(&self, key: u64) -> Option<&TranspositionInfo> {
        self.transposition_table.get(&key)
    }

    fn insert_tt_entry(&mut self, key: u64, val: TranspositionInfo) {
        self.transposition_table.insert(key, val);
    }

    pub fn evaluate(board: &Board) -> Score {
        let get_material_and_positional_score = |colour: Colour| {
            board
                .get_piece_positions(colour)
                .iter()
                .map(|pos| {
                    let piece = board[*pos]
                        .get_piece()
                        .expect("Bit board should return positions with pieces");
                    board.get_positional_score(*pos)
                        + match piece.get_kind() {
                            PieceKind::Rook => Score(500),
                            PieceKind::Pawn => Score(100),
                            PieceKind::Queen => Score(900),
                            PieceKind::Bishop => Score(330),
                            PieceKind::Knight => Score(320),
                            PieceKind::King => Score(0),
                        }
                })
                .sum::<Score>()
        };
        get_material_and_positional_score(board.get_turn())
            - get_material_and_positional_score(board.get_turn().other_colour())
    }

    fn move_ordering(board: &Board, moves: Vec<LegalMove>) -> Vec<LegalMove> {
        todo!();
    }

    fn quiescence_search(
        board: &Board,
        mut alpha: Score,
        beta: Score,
    ) -> (Score, Vec<LegalMove>, usize) {
        let mut searched_positions: usize = 0;
        let static_eval = Engine::evaluate(board);
        let mut best_value = static_eval;
        let mut pvs = Vec::new();
        // Stand pat
        if best_value >= beta {
            // Fail soft beta cut off
            return (best_value, pvs, 1);
        }
        if best_value > alpha {
            alpha = best_value;
        }
        for mv in board.get_all_legal_capturing_move() {
            let (new_board, game_state) = board.clone().make_legal_move(mv);
            let mut score: Score;
            let mut deeper_pvs = Vec::new();
            match game_state {
                GameState::Draw(_) => {
                    score = Score(0);
                    searched_positions += 1;
                }
                GameState::CheckMate { winner } => {
                    score = if winner == new_board.get_turn() {
                        Score(isize::MAX)
                    } else {
                        Score(isize::MIN + 1)
                    };
                    searched_positions += 1;
                }
                GameState::Ongoing => {
                    let add_searched;
                    (score, deeper_pvs, add_searched) =
                        Engine::quiescence_search(&new_board, -beta, -alpha);
                    searched_positions += add_searched + 1;
                    score = -score; // Negate score
                }
            }
            if score > best_value {
                best_value = score;
                pvs.push(mv);
                pvs.append(&mut deeper_pvs);
                if score > alpha {
                    alpha = best_value;
                }
            }
            if score >= beta {
                break; // fail soft beta cut off, play is too good for other player to allow
            }
        }
        (best_value, pvs, searched_positions)
    }

    pub fn alpha_beta_negamax_search(
        board: &Board,
        depth_left: usize,
        mut alpha: Score,
        beta: Score,
    ) -> (Score, Vec<LegalMove>, usize) {
        // Alpha beta pruning negated minimax search
        let mut searched_positions: usize = 0;
        if depth_left == 0 {
            return (Engine::evaluate(board), Vec::new(), 1);
            // return Engine::quiescence_search(board, alpha, beta);
        }
        let mut best_value = Score(isize::MIN);
        let mut pvs: Vec<LegalMove> = Vec::new();
        for mv in board.get_all_legal_moves() {
            let (new_board, game_state) = board.clone().make_legal_move(mv);
            let mut score: Score;
            let mut deeper_pvs = Vec::new();
            match game_state {
                GameState::Draw(_) => {
                    score = Score(0);
                    searched_positions += 1;
                }
                GameState::CheckMate { winner } => {
                    score = if winner == new_board.get_turn() {
                        Score(isize::MIN + 1)
                    } else {
                        Score(isize::MAX)
                    };
                    searched_positions += 1;
                }
                GameState::Ongoing => {
                    let add_searched;
                    (score, deeper_pvs, add_searched) = Engine::alpha_beta_negamax_search(
                        &new_board,
                        depth_left - 1,
                        -beta,
                        -alpha,
                    );
                    score = -score; // Negate score
                    searched_positions += add_searched + 1;
                }
            }
            if score > best_value {
                best_value = score;
                pvs.clear();
                pvs.push(mv);
                pvs.extend(deeper_pvs);
                if score > alpha {
                    alpha = best_value;
                }
            }
            if score >= beta {
                break; // fail soft beta cut off
            }
        }
        (best_value, pvs, searched_positions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_standard_board() {
        let board = Board::create_standard();
        assert_eq!(Engine::evaluate(&board), Score(0));
    }
    #[test]
    fn test_evaluate_board_complex() {
        let mut board = Board::create_standard();
        (board, _) = board.make_legal_move(LegalMove::new_unchecked(
            BoardPos::new(1),
            BoardPos::new(16),
            None,
        ));
        let (a, b, c) =
            Engine::alpha_beta_negamax_search(&board, 4, Score(isize::MIN + 1), Score(isize::MAX));
        (board, _) = board.make_legal_move(*b.first().unwrap());
        let eval = Engine::evaluate(&board);
        eprintln!("eval after engine moved: {eval:?}");
        panic!("end");
    }
}
