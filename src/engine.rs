use std::{
    collections::HashMap,
    iter::Sum,
    ops::{Add, Neg, Sub},
    time::{Duration, Instant},
};

use bevy::ecs::system::In;

use crate::chess_board::*;
type ZobristHash = u64;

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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TranspositionInfo {
    depth: usize,
    score: Score,
    node_type: TTNodeType,
    best_move: Option<LegalMove>,
    signature: ZobristHash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engine {
    transposition_table: HashMap<u64, TranspositionInfo>,
}

impl Engine {
    pub fn new() -> Self {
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

    fn move_ordering(&self, board: &Board, mut moves: Vec<LegalMove>) -> Vec<LegalMove> {
        let start = Instant::now();
        if let Some(tt_entry) = self.get_tt_entry(board.get_zobrist_hash()) {
            if tt_entry.signature == board.get_zobrist_hash() {
                // Not index collision
                if let Some(best_move) = tt_entry.best_move {
                    let best_move_idx = moves.iter().position(|mv| *mv == best_move).expect(
                        "Best move from transposition table should be in the legal moves vector",
                    );
                    moves.swap(0, best_move_idx);
                }
            } else {
                eprintln!("Idex collions hash detecEd");
            }
        }
        let duration = start.elapsed();
        eprintln!("Move ordering took {duration:?}");
        moves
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
        &mut self,
        board: &Board,
        depth_left: usize,
        mut alpha: Score,
        beta: Score,
    ) -> (Score, Option<LegalMove>, usize) {
        // Alpha beta pruning negated minimax search with transposition table
        let mut searched_positions: usize = 1;
        if let Some(tt_entry) = self.get_tt_entry(board.get_zobrist_hash()) {
            let cut_off_condition = match tt_entry.node_type {
                TTNodeType::Exact => true,
                TTNodeType::Lower => tt_entry.score >= beta,
                TTNodeType::Upper => tt_entry.score < alpha,
            };
            if tt_entry.signature == board.get_zobrist_hash()
                && tt_entry.depth >= depth_left
                && cut_off_condition
            {
                // Transpositon table cut off
                return (tt_entry.score, tt_entry.best_move, 0);
            };
        }
        if depth_left == 0 {
            let start = Instant::now();
            let evaluation = Engine::evaluate(board);
            let duration = start.elapsed();
            eprintln!("time to evaluate: {duration:?}");
            self.insert_tt_entry(
                board.get_zobrist_hash(),
                TranspositionInfo {
                    depth: depth_left,
                    score: evaluation,
                    node_type: TTNodeType::Exact,
                    best_move: None,
                    signature: board.get_zobrist_hash(),
                },
            );
            return (evaluation, None, 1);
            // return Engine::quiescence_search(board, alpha, beta);
        }
        let mut best_value = Score(isize::MIN);
        let mut best_move = None;
        let mut pvs: Option<LegalMove> = None;
        let mut node_type = TTNodeType::Upper;
        for mv in self.move_ordering(board, board.get_all_legal_moves()) {
            let start = Instant::now();
            let cloned_board = board.clone();
            let duration = start.elapsed();
            eprintln!("time to clone board: {duration:?}");
            let start = Instant::now();
            let (new_board, game_state) = board.clone().make_legal_move(mv);
            let duration = start.elapsed();
            eprintln!("time to make legal move: {duration:?}");
            let mut score: Score;
            match game_state {
                GameState::Draw(_) => {
                    score = Score(0);
                }
                GameState::CheckMate { winner } => {
                    score = if winner == new_board.get_turn() {
                        Score(isize::MIN + 2)
                    } else {
                        Score(isize::MAX - 1)
                    };
                }
                GameState::Ongoing => {
                    let add_searched;
                    (score, _, add_searched) =
                        self.alpha_beta_negamax_search(&new_board, depth_left - 1, -beta, -alpha);
                    score = -score; // Negate score
                    searched_positions += add_searched;
                }
            }
            if score > best_value {
                best_value = score;
                best_move = Some(mv);
                pvs = Some(mv);
                if score > alpha {
                    alpha = best_value;
                    node_type = TTNodeType::Exact;
                }
            }
            if score >= beta {
                break; // fail soft beta cut off
            }
        }
        self.insert_tt_entry(
            board.get_zobrist_hash(),
            TranspositionInfo {
                depth: depth_left,
                score: best_value,
                node_type,
                best_move,
                signature: board.get_zobrist_hash(),
            },
        );
        (best_value, pvs, searched_positions)
    }

    pub fn iterative_deepening_search(
        &mut self,
        board: &Board,
        depth: usize,
    ) -> (Score, Option<LegalMove>, usize) {
        let mut moves_searched: usize = 1;
        let mut score = Score(0);
        let mut best_move = None;
        for search_depth in 1..=depth {
            let (sc, mv, add_moves_searched) = self.alpha_beta_negamax_search(
                board,
                search_depth,
                Score(isize::MIN + 1),
                Score(isize::MAX),
            );
            best_move = mv;
            score = sc;
            moves_searched += add_moves_searched;
            if score.0.abs() > 10000 {
                break;
            }
        }
        (score, best_move, moves_searched)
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
    }
}
