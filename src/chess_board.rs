use crate::engine::*;
use bevy::ecs::{component::Component, error::panic, resource::Resource};
use iter_tools::Itertools;
use rand::Rng;
use std::{
    collections::{hash_map, HashMap},
    fmt::Display,
    hash::Hash,
    ops::{Add, Deref, DerefMut, Index, IndexMut},
    time::Instant,
    u8,
};
macro_rules! sq {
    ($kind:ident, $colour:ident) => {
        Square(Some(Piece {
            kind: PieceKind::$kind,
            colour: Colour::$colour,
        }))
    };
    () => {
        Square(None)
    };
}
type Row = u8;
type Column = u8;
type ZobristHash = u64;
const PIECE_KINDS: usize = 12;
const SQUARES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceKind {
    King,
    Rook,
    Pawn,
    Queen,
    Bishop,
    Knight,
}

impl PieceKind {
    fn get_move_functions(&self) -> Vec<Box<dyn Fn(&BoardPos) -> Option<BoardPos>>> {
        match *self {
            Self::Knight => vec![
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_south_west,
                    BoardPos::try_move_down,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_south_west,
                    BoardPos::try_move_left,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_south_east,
                    BoardPos::try_move_down,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_south_east,
                    BoardPos::try_move_right,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_north_east,
                    BoardPos::try_move_up,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_north_east,
                    BoardPos::try_move_right,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_north_west,
                    BoardPos::try_move_up,
                ])),
                Box::new(BoardPos::chain_try_moves(vec![
                    BoardPos::try_move_diag_north_west,
                    BoardPos::try_move_left,
                ])),
            ],
            Self::King => vec![
                Box::new(BoardPos::try_move_up),
                Box::new(BoardPos::try_move_down),
                Box::new(BoardPos::try_move_left),
                Box::new(BoardPos::try_move_right),
                Box::new(BoardPos::try_move_diag_north_east),
                Box::new(BoardPos::try_move_diag_south_east),
                Box::new(BoardPos::try_move_diag_south_west),
                Box::new(BoardPos::try_move_diag_north_west),
            ],

            Self::Rook => vec![
                Box::new(BoardPos::try_move_up),
                Box::new(BoardPos::try_move_down),
                Box::new(BoardPos::try_move_left),
                Box::new(BoardPos::try_move_right),
            ],

            Self::Queen => vec![
                Box::new(BoardPos::try_move_up),
                Box::new(BoardPos::try_move_down),
                Box::new(BoardPos::try_move_left),
                Box::new(BoardPos::try_move_right),
                Box::new(BoardPos::try_move_diag_north_east),
                Box::new(BoardPos::try_move_diag_south_east),
                Box::new(BoardPos::try_move_diag_south_west),
                Box::new(BoardPos::try_move_diag_north_west),
            ],

            Self::Bishop => vec![
                Box::new(BoardPos::try_move_diag_north_east),
                Box::new(BoardPos::try_move_diag_south_east),
                Box::new(BoardPos::try_move_diag_south_west),
                Box::new(BoardPos::try_move_diag_north_west),
            ],
            Self::Pawn => Vec::new(),
        }
    }

    fn is_ray_piece(&self) -> bool {
        match *self {
            Self::King => false,
            Self::Rook => true,
            Self::Pawn => false,
            Self::Knight => false,
            Self::Queen => true,
            Self::Bishop => true,
        }
    }

    const PAWN_PST: [isize; 64] = [
        0, 0, 0, 0, 0, 0, 0, 0, 50, 50, 50, 50, 50, 50, 50, 50, 10, 10, 20, 30, 30, 20, 10, 10, 5,
        5, 10, 25, 25, 10, 5, 5, 0, 0, 0, 20, 20, 0, 0, 0, 5, -5, -10, 0, 0, -10, -5, 5, 5, 10, 10,
        -20, -20, 10, 10, 5, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    const KNIGHT_PST: [isize; 64] = [
        -50, -40, -30, -30, -30, -30, -40, -50, -40, -20, 0, 0, 0, 0, -20, -40, -30, 0, 10, 15, 15,
        10, 0, -30, -30, 5, 15, 20, 20, 15, 5, -30, -30, 0, 15, 20, 20, 15, 0, -30, -30, 5, 10, 15,
        15, 10, 5, -30, -40, -20, 0, 5, 5, 0, -20, -40, -50, -40, -30, -30, -30, -30, -40, -50,
    ];
    const BISHOP_PST: [isize; 64] = [
        -20, -10, -10, -10, -10, -10, -10, -20, -10, 0, 0, 0, 0, 0, 0, -10, -10, 0, 5, 10, 10, 5,
        0, -10, -10, 5, 5, 10, 10, 5, 5, -10, -10, 0, 10, 10, 10, 10, 0, -10, -10, 10, 10, 10, 10,
        10, 10, -10, -10, 5, 0, 0, 0, 0, 5, -10, -20, -10, -10, -10, -10, -10, -10, -20,
    ];
    const ROOK_PST: [isize; 64] = [
        0, 0, 0, 0, 0, 0, 0, 0, 5, 10, 10, 10, 10, 10, 10, 5, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0,
        0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0,
        -5, 0, 0, 0, 5, 5, 0, 0, 0,
    ];
    const QUEEN_PST: [isize; 64] = [
        -20, -10, -10, -5, -5, -10, -10, -20, -10, 0, 0, 0, 0, 0, 0, -10, -10, 0, 5, 5, 5, 5, 0,
        -10, -5, 0, 5, 5, 5, 5, 0, -5, 0, 0, 5, 5, 5, 5, 0, -5, -10, 5, 5, 5, 5, 5, 0, -10, -10, 0,
        5, 0, 0, 0, 0, -10, -20, -10, -10, -5, -5, -10, -10, -20,
    ];
    const KING_PST_MID_GAME: [isize; 64] = [
        -30, -40, -40, -50, -50, -40, -40, -30, -30, -40, -40, -50, -50, -40, -40, -30, -30, -40,
        -40, -50, -50, -40, -40, -30, -30, -40, -40, -50, -50, -40, -40, -30, -20, -30, -30, -40,
        -40, -30, -30, -20, -10, -20, -20, -20, -20, -20, -20, -10, 20, 20, 0, 0, 0, 0, 20, 20, 20,
        30, 10, 0, 0, 10, 30, 20,
    ];
    const KING_PST_END_GAME: [isize; 64] = [
        -50, -40, -30, -20, -20, -30, -40, -50, -30, -20, -10, 0, 0, -10, -20, -30, -30, -10, 20,
        30, 30, 20, -10, -30, -30, -10, 30, 40, 40, 30, -10, -30, -30, -10, 30, 40, 40, 30, -10,
        -30, -30, -10, 20, 30, 30, 20, -10, -30, -30, -30, 0, 0, 0, 0, -30, -30, -50, -30, -30,
        -30, -30, -30, -30, -50,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Colour {
    Black,
    White,
}

impl Colour {
    const WHITE_EN_PASSANT_ROW: Row = 4;
    const BLACK_EN_PASSANT_ROW: Row = 3;
    const WHITE_PAWN_ROW: Row = 1;
    const BLACK_PAWN_ROW: Row = 6;
    const WHITE_PROMOTION_ROW: Row = 7;
    const BLACK_PROMOTION_ROW: Row = 0;
    pub fn other_colour(&self) -> Self {
        match *self {
            Colour::Black => Colour::White,
            Colour::White => Colour::Black,
        }
    }
    fn get_en_passant_row(&self) -> Row {
        match *self {
            Colour::Black => Colour::BLACK_EN_PASSANT_ROW,
            Colour::White => Colour::WHITE_EN_PASSANT_ROW,
        }
    }

    fn get_starting_pawn_row(&self) -> Row {
        match *self {
            Colour::Black => Colour::BLACK_PAWN_ROW,
            Colour::White => Colour::WHITE_PAWN_ROW,
        }
    }

    fn get_promotion_row(&self) -> Row {
        match *self {
            Colour::Black => Colour::BLACK_PROMOTION_ROW,
            Colour::White => Colour::WHITE_PROMOTION_ROW,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnPassantDirection {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CastleType {
    Long,
    Short,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    Ongoing,
    Draw(DrawReason),
    CheckMate { winner: Colour },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawReason {
    Stalemate,
    ThreeFoldRepetition,
    FiftyMoveRule,
    InsufficientMaterial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum BoardDirection {
    Vertical,
    Horizontal,
    DiagonalNE,
    DiagonalNW,
}

impl BoardDirection {
    fn get_move_functions(
        &self,
    ) -> (
        fn(&BoardPos) -> Option<BoardPos>,
        fn(&BoardPos) -> Option<BoardPos>,
    ) {
        match *self {
            Self::Vertical => (BoardPos::try_move_up, BoardPos::try_move_down),
            Self::Horizontal => (BoardPos::try_move_right, BoardPos::try_move_left),
            Self::DiagonalNE => (
                BoardPos::try_move_diag_north_east,
                BoardPos::try_move_diag_south_west,
            ),
            Self::DiagonalNW => (
                BoardPos::try_move_diag_north_west,
                BoardPos::try_move_diag_south_east,
            ),
        }
    }

    fn relative_directions(idx1: BoardPos, idx2: BoardPos) -> Option<BoardDirection> {
        if idx1.get_row() == idx2.get_row() {
            Some(BoardDirection::Horizontal)
        } else if idx1.get_column() == idx2.get_column() {
            Some(BoardDirection::Vertical)
        } else if idx1.is_in_same_north_east_diagonal(idx2) {
            Some(BoardDirection::DiagonalNE)
        } else if idx1.is_in_same_north_west_diagonal(idx2) {
            Some(BoardDirection::DiagonalNW)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToMove(Colour);
impl Deref for ToMove {
    type Target = Colour;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl ToMove {
    pub fn new(colour: Colour) -> Self {
        ToMove(colour)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component, Hash)]
pub struct Piece {
    kind: PieceKind,
    colour: Colour,
}

impl Piece {
    pub fn get_kind(&self) -> PieceKind {
        self.kind
    }
    pub fn get_colour(&self) -> Colour {
        self.colour
    }
    pub fn new(kind: PieceKind, colour: Colour) -> Piece {
        Piece { kind, colour }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Square(Option<Piece>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Component)]
pub struct BoardPos(u8);

impl BoardPos {
    pub fn new(pos: u8) -> Self {
        BoardPos(pos)
    }

    pub fn new_from_rc(row: u8, col: u8) -> Self {
        BoardPos(row * 8 + col)
    }

    fn get_row(&self) -> u8 {
        self.0 / 8
    }

    fn get_column(&self) -> u8 {
        self.0 % 8
    }

    fn is_in_same_column_or_row(&self, idx: BoardPos) -> bool {
        self.get_row() == idx.get_row() || self.get_column() == idx.get_column()
    }

    fn is_in_same_diagonal(&self, idx: BoardPos) -> bool {
        let row_diff = self.get_row().abs_diff(idx.get_row());
        let column_diff = self.get_column().abs_diff(idx.get_column());
        column_diff == row_diff
    }

    fn is_in_same_north_east_diagonal(&self, idx: BoardPos) -> bool {
        let row_diff = self.get_row() as isize - idx.get_row() as isize;
        let column_diff = self.get_column() as isize - idx.get_column() as isize;
        column_diff == row_diff
    }
    fn is_in_same_north_west_diagonal(&self, idx: BoardPos) -> bool {
        let row_diff = self.get_row() as isize - idx.get_row() as isize;
        let column_diff = self.get_column() as isize - idx.get_column() as isize;
        column_diff == -row_diff
    }

    pub fn try_move_up(&self) -> Option<BoardPos> {
        if self.get_row() < 7 {
            Some(BoardPos::new(self.0 + 8))
        } else {
            None
        }
    }

    pub fn try_move_down(&self) -> Option<BoardPos> {
        if self.get_row() > 0 {
            Some(BoardPos::new(self.0 - 8))
        } else {
            None
        }
    }

    pub fn try_move_left(&self) -> Option<BoardPos> {
        if self.get_column() > 0 {
            Some(BoardPos::new(self.0 - 1))
        } else {
            None
        }
    }

    pub fn try_move_right(&self) -> Option<BoardPos> {
        if self.get_column() < 7 {
            Some(BoardPos::new(self.0 + 1))
        } else {
            None
        }
    }

    pub fn chain_try_moves(
        moves: Vec<impl Fn(&BoardPos) -> Option<BoardPos>>,
    ) -> impl Fn(&BoardPos) -> Option<BoardPos> {
        move |idx: &BoardPos| moves.iter().try_fold(*idx, |acc, elem| elem(&acc))
    }

    pub fn try_move_diag_north_east(&self) -> Option<BoardPos> {
        BoardPos::chain_try_moves(vec![BoardPos::try_move_up, BoardPos::try_move_right])(self)
    }

    pub fn try_move_diag_north_west(&self) -> Option<BoardPos> {
        BoardPos::chain_try_moves(vec![BoardPos::try_move_up, BoardPos::try_move_left])(self)
    }
    pub fn try_move_diag_south_east(&self) -> Option<BoardPos> {
        BoardPos::chain_try_moves(vec![BoardPos::try_move_down, BoardPos::try_move_right])(self)
    }
    pub fn try_move_diag_south_west(&self) -> Option<BoardPos> {
        BoardPos::chain_try_moves(vec![BoardPos::try_move_down, BoardPos::try_move_left])(self)
    }
}

impl Add for BoardPos {
    type Output = BoardPos;
    fn add(self, rhs: Self) -> Self::Output {
        BoardPos::new(self.0 + rhs.0)
    }
}

impl From<BoardPos> for usize {
    fn from(value: BoardPos) -> Self {
        value.0 as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Resource)]
pub struct Board {
    squares: [Square; 64],
    pub turn: ToMove,
    in_check: bool,
    castle_rights: CastleRights,
    en_passant_column: Option<Column>,
    king_pos: KingPositions,
    piece_bitboards: PieceBitBoards,
    past_position_history: Vec<ZobristHash>,
    half_move_clock_stack: Vec<usize>,
    half_move_clock: usize,
    zobrist: Zobrist,
    captured_piece: Option<Piece>,
    state_stack: Vec<BoardState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct BoardState {
    castle_rights: CastleRights,
    en_passant_column: Option<Column>,
    king_pos: KingPositions,
    piece_bitboards: PieceBitBoards,
    in_check: bool,
    zobrist_hash: ZobristHash,
    captured_piece: Option<Piece>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PastPosition {
    bitboards: PieceBitBoards,
    castle_right: CastleRights,
    last_move: Option<LegalMove>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Zobrist {
    pub table: [[u64; PIECE_KINDS]; SQUARES],
    pub side: u64,
    pub castle_rights: [u64; 4],
    pub en_passants: [u64; 8],
    pub zobrist_hash: u64,
}

impl Zobrist {
    fn new() -> Self {
        let mut rng = rand::rng();
        let mut table = [[0u64; PIECE_KINDS]; SQUARES];
        for square in 0..SQUARES {
            for piece_kind in 0..PIECE_KINDS {
                table[square][piece_kind] = rng.random();
            }
        }
        let mut zobrist = Self {
            table,
            side: rng.random(),
            castle_rights: [rng.random(), rng.random(), rng.random(), rng.random()],
            en_passants: [
                rng.random(),
                rng.random(),
                rng.random(),
                rng.random(),
                rng.random(),
                rng.random(),
                rng.random(),
                rng.random(),
            ],
            zobrist_hash: 0u64,
        };
        let initial_squares = Board::get_starting_squares();
        for (idx, sq) in initial_squares.iter().enumerate() {
            if let Some(piece) = sq.get_piece() {
                zobrist.zobrist_hash ^= table[idx][Zobrist::piece_to_idx(piece)];
            }
        }
        for rand in zobrist.castle_rights {
            zobrist.zobrist_hash ^= rand;
        }
        zobrist
    }

    fn piece_to_idx(piece: Piece) -> usize {
        let idx = match piece.kind {
            PieceKind::King => 0,
            PieceKind::Rook => 1,
            PieceKind::Pawn => 2,
            PieceKind::Queen => 3,
            PieceKind::Bishop => 4,
            PieceKind::Knight => 5,
        };
        idx + match piece.colour {
            Colour::Black => 6,
            Colour::White => 0,
        }
    }

    fn castle_right_to_idx(colour: Colour, castle_type: CastleType) -> usize {
        match (colour, castle_type) {
            (Colour::White, CastleType::Short) => 0,
            (Colour::White, CastleType::Long) => 1,
            (Colour::Black, CastleType::Short) => 2,
            (Colour::Black, CastleType::Long) => 3,
        }
    }

    fn en_passant_column_to_idx(column: u8) -> usize {
        column as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PieceBitBoards {
    black: u64,
    white: u64,
}

impl Default for PieceBitBoards {
    fn default() -> Self {
        PieceBitBoards {
            black: 0xFFFF << 48,
            white: 0xFFFF,
        }
    }
}

impl PieceBitBoards {
    fn get(&self, colour: Colour, idx: u8) -> bool {
        match colour {
            Colour::Black => (self.black >> idx) & 1 == 1,
            Colour::White => (self.white >> idx) & 1 == 1,
        }
    }

    fn set(&mut self, colour: Colour, idx: u8, bit: bool) {
        let mask = 1u64 << idx;
        let target = match colour {
            Colour::Black => &mut self.black,
            Colour::White => &mut self.white,
        };
        if bit {
            *target |= mask;
        } else {
            *target &= !mask;
        }
    }

    fn move_bit(&mut self, colour: Colour, from: BoardPos, to: BoardPos) {
        self.set(colour, from.0, false);
        self.set(colour, to.0, true);
        self.set(colour.other_colour(), to.0, false); // In case of capturing move
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct LongShortCastleRights {
    long: bool,
    short: bool,
}

impl Default for LongShortCastleRights {
    fn default() -> Self {
        LongShortCastleRights {
            long: true,
            short: true,
        }
    }
}

impl LongShortCastleRights {
    fn get(&self, castle_type: CastleType) -> bool {
        match castle_type {
            CastleType::Long => self.long,
            CastleType::Short => self.short,
        }
    }

    fn set(&mut self, castle_type: CastleType, val: bool) {
        match castle_type {
            CastleType::Long => self.long = val,
            CastleType::Short => self.short = val,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct CastleRights {
    black: LongShortCastleRights,
    white: LongShortCastleRights,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct KingPositions {
    black: BoardPos,
    white: BoardPos,
}
impl KingPositions {
    fn get(&self, colour: Colour) -> BoardPos {
        match colour {
            Colour::Black => self.black,
            Colour::White => self.white,
        }
    }

    fn set(&mut self, pos: BoardPos, colour: Colour) {
        match colour {
            Colour::Black => {
                self.black = pos;
            }
            Colour::White => {
                self.white = pos;
            }
        }
    }
}

impl Default for KingPositions {
    fn default() -> Self {
        KingPositions {
            black: BoardPos(60),
            white: BoardPos(4),
        }
    }
}

impl CastleRights {
    pub fn get(&self, colour: Colour, castle_type: CastleType) -> bool {
        match colour {
            Colour::Black => self.black.get(castle_type),
            Colour::White => self.white.get(castle_type),
        }
    }

    pub fn set(&mut self, colour: Colour, castle_type: CastleType, val: bool) {
        match colour {
            Colour::Black => self.black.set(castle_type, val),
            Colour::White => self.white.set(castle_type, val),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    from: BoardPos,
    to: BoardPos,
    promotion_type: Option<PieceKind>,
}

impl Move {
    pub fn new(from: BoardPos, to: BoardPos, promotion_type: Option<PieceKind>) -> Self {
        Move {
            from,
            to,
            promotion_type,
        }
    }

    pub fn to(&self) -> BoardPos {
        self.to
    }

    pub fn from(&self) -> BoardPos {
        self.from
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LegalMove(Move);

impl Deref for LegalMove {
    type Target = Move;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for LegalMove {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl LegalMove {
    pub fn new_unchecked(from: BoardPos, to: BoardPos, promotion_type: Option<PieceKind>) -> Self {
        LegalMove(Move {
            from,
            to,
            promotion_type,
        })
    }

    pub fn with_promotion_type(mut self, promotion_type: PieceKind) -> Self {
        self.promotion_type = Some(promotion_type);
        self
    }

    pub fn get_promotion_kind(&self) -> Option<PieceKind> {
        self.0.promotion_type
    }
}

enum MoveError {
    OutOfBound,
    PieceNotExists,
}

impl Square {
    pub fn get_piece(self) -> Option<Piece> {
        if let Square(Some(piece)) = self {
            return Some(piece);
        }
        None
    }
}

impl Default for ToMove {
    fn default() -> Self {
        ToMove(Colour::White)
    }
}

impl Default for Board {
    fn default() -> Self {
        Board::create_standard()
    }
}

impl Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let piece = match self.kind {
            PieceKind::King => "king",
            PieceKind::Rook => "rook",
            PieceKind::Pawn => "pawn",
            PieceKind::Queen => "queen",
            PieceKind::Bishop => "bishop",
            PieceKind::Knight => "knight",
        };
        let colour = match self.colour {
            Colour::Black => "_black",
            Colour::White => "_white",
        };
        write!(f, "{piece}{colour}")
    }
}

impl Index<BoardPos> for Board {
    type Output = Square;
    fn index(&self, index: BoardPos) -> &Self::Output {
        &self.squares[index.0 as usize]
    }
}
impl IndexMut<BoardPos> for Board {
    fn index_mut(&mut self, index: BoardPos) -> &mut Self::Output {
        &mut self.squares[index.0 as usize]
    }
}

impl BoardPos {
    pub const A1: BoardPos = BoardPos(0);
    pub const B1: BoardPos = BoardPos(1);
    pub const H1: BoardPos = BoardPos(7);
    pub const E1: BoardPos = BoardPos(4);
    pub const F1: BoardPos = BoardPos(5);
    pub const G1: BoardPos = BoardPos(6);
    pub const C1: BoardPos = BoardPos(2);
    pub const D1: BoardPos = BoardPos(3);
    pub const A8: BoardPos = BoardPos(56);
    pub const B8: BoardPos = BoardPos(1 + 56);
    pub const H8: BoardPos = BoardPos(7 + 56);
    pub const E8: BoardPos = BoardPos(4 + 56);
    pub const F8: BoardPos = BoardPos(5 + 56);
    pub const G8: BoardPos = BoardPos(6 + 56);
    pub const C8: BoardPos = BoardPos(2 + 56);
    pub const D8: BoardPos = BoardPos(3 + 56);
    const WHITE_EN_PASSANT_IDXS: [BoardPos; 8] = [
        BoardPos(32),
        BoardPos(32 + 1),
        BoardPos(32 + 2),
        BoardPos(32 + 3),
        BoardPos(32 + 4),
        BoardPos(32 + 5),
        BoardPos(32 + 6),
        BoardPos(32 + 7),
    ];
    const BLACK_EN_PASSANT_IDXS: [BoardPos; 8] = [
        BoardPos(24),
        BoardPos(24 + 1),
        BoardPos(24 + 2),
        BoardPos(24 + 3),
        BoardPos(24 + 4),
        BoardPos(24 + 5),
        BoardPos(24 + 6),
        BoardPos(24 + 7),
    ];
}

impl Board {
    pub fn get_turn(&self) -> Colour {
        self.turn.0
    }

    pub fn in_check(&self) -> bool {
        self.in_check
    }

    pub fn next_turn(&mut self) {
        self.turn.0 = self.turn.other_colour();
        self.zobrist.zobrist_hash ^= self.zobrist.side;
    }

    pub fn has_castle_rights(&self, castle_type: CastleType) -> bool {
        self.castle_rights.get(self.turn.0, castle_type)
    }

    fn get_current_turn_king_pos(&self) -> BoardPos {
        self.king_pos.get(self.turn.0)
    }

    pub fn get_zobrist_hash(&self) -> ZobristHash {
        self.zobrist.zobrist_hash
    }

    fn zobrist_update_move_piece(&mut self, from: BoardPos, to: BoardPos) {
        let piece_moved = self[from].get_piece().expect("Should exist for legal move");
        // Xor piece zobrist of starting square
        self.zobrist.zobrist_hash ^=
            self.zobrist.table[usize::from(from)][Zobrist::piece_to_idx(piece_moved)];
        // Check if capturing, if so remove zobrist of caputured piece
        if let Some(piece) = self[to].get_piece() {
            self.zobrist.zobrist_hash ^=
                self.zobrist.table[usize::from(to)][Zobrist::piece_to_idx(piece)]
        }
        // Xor piece zobrist of target square
        self.zobrist.zobrist_hash ^=
            self.zobrist.table[usize::from(to)][Zobrist::piece_to_idx(piece_moved)];
    }

    fn move_piece(&mut self, from: BoardPos, to: BoardPos) {
        let piece_to_move = self[from]
            .get_piece()
            .expect("Should be piece, fn assumes valid move");
        self.zobrist_update_move_piece(from, to);
        self.piece_bitboards
            .move_bit(piece_to_move.colour, from, to);
        self[to] = Square(Some(piece_to_move));
        self[from] = sq!();
    }

    fn update_en_passant(&mut self, mv: LegalMove) {
        if let Some(column) = self.en_passant_column {
            // Remove previous en passant zobrist
            self.zobrist.zobrist_hash ^=
                self.zobrist.en_passants[Zobrist::en_passant_column_to_idx(column)]
        }

        if self.move_en_passant_type(&mv).is_some() {
            self.zobrist.zobrist_hash ^=
                self.zobrist.en_passants[Zobrist::en_passant_column_to_idx(mv.to.get_column())];
            self.en_passant_column = Some(mv.to.get_column());
        }
    }

    fn disable_castle_rights(&mut self, colour: Colour, castle_type: CastleType) {
        if self.castle_rights.get(colour, castle_type) {
            // Update zobrist_hash
            self.zobrist.zobrist_hash ^=
                self.zobrist.castle_rights[Zobrist::castle_right_to_idx(colour, castle_type)];
            // Update castle right
            self.castle_rights.set(colour, castle_type, false);
        }
    }

    pub fn get_piece_positions(&self, colour: Colour) -> Vec<BoardPos> {
        let mut vec = Vec::new();
        for pos in 0..64u8 {
            if self.piece_bitboards.get(colour, pos) {
                vec.push(BoardPos(pos));
            }
        }
        vec
    }

    pub fn get_all_legal_moves(&self) -> Vec<LegalMove> {
        let mut legal_moves = Vec::new();
        for piece_pos in self.get_piece_positions(self.get_turn()) {
            // For each piece
            for to in self.legal_movable_squares(piece_pos) {
                if to.get_row() == self.get_turn().get_promotion_row()
                    && self[piece_pos]
                        .get_piece()
                        .expect("Should be non empty square")
                        .kind
                        == PieceKind::Pawn
                {
                    // Add queen promotion and under promotion special cases
                    legal_moves.push(LegalMove::new_unchecked(
                        piece_pos,
                        to,
                        Some(PieceKind::Queen),
                    ));
                    legal_moves.push(LegalMove::new_unchecked(
                        piece_pos,
                        to,
                        Some(PieceKind::Knight),
                    ));
                } else {
                    legal_moves.push(LegalMove::new_unchecked(piece_pos, to, None));
                }
            }
        }
        legal_moves
    }

    pub fn get_all_legal_capturing_move(&self) -> Vec<LegalMove> {
        let legal_moves = self.get_all_legal_moves();
        legal_moves
            .into_iter()
            .filter(|LegalMove(mv)| self[mv.to()].get_piece().is_some())
            .collect()
    }

    fn is_checkmate(&self, colour: Colour) -> bool {
        if !self.in_check() {
            return false;
        }
        for pos in self.get_piece_positions(colour) {
            if !self.legal_movable_squares(pos).is_empty() {
                return false;
            }
        }
        true
    }

    fn is_insuffient_material(&self) -> bool {
        let mut piece_kinds = HashMap::new();
        for colour in [Colour::White, Colour::Black] {
            piece_kinds.insert(
                colour,
                self.get_piece_positions(colour)
                    .iter()
                    .map(|pos| {
                        self[*pos]
                            .get_piece()
                            .expect("Piece bitboard should be correct")
                            .kind
                    })
                    .collect::<Vec<PieceKind>>(),
            );
        }
        //eprintln!("checking insuff material, piece kinds: {piece_kinds:?}");
        for (k, v) in piece_kinds.iter() {
            if v.len() > 3 {
                return false;
            } else if v.len() == 3 {
                // 3 pieces, check if knight kinght king against king
                if piece_kinds
                    .get(&k.other_colour())
                    .expect("Other colour entry should exist")
                    .len()
                    != 1
                {
                    return false;
                } else if [
                    PieceKind::Queen,
                    PieceKind::Rook,
                    PieceKind::Pawn,
                    PieceKind::Bishop,
                ]
                .map(|piece_kind| v.contains(&piece_kind))
                .iter()
                .any(|a| *a)
                {
                    return false;
                }
            } else if [PieceKind::Queen, PieceKind::Rook, PieceKind::Pawn]
                .map(|piece_kind| v.contains(&piece_kind))
                .iter()
                .any(|a| *a)
            {
                // Has non-king piece that is a rook, queen or pawn
                return false;
            }
        }
        true
    }

    fn is_stalemate(&self, colour: Colour) -> bool {
        if self.in_check() {
            return false;
        }
        for pos in self.get_piece_positions(colour) {
            if !self.legal_movable_squares(pos).is_empty() {
                return false;
            }
        }
        true
    }

    fn is_end_game(&self) -> bool {
        let mut is_end_game = true;
        for colour in [Colour::Black, Colour::White] {
            let no_queen = !self.get_piece_positions(colour).iter().any(|pos| {
                self[*pos]
                    .get_piece()
                    .expect("Bit board should be valid")
                    .kind
                    == PieceKind::Queen
            });
            let one_or_less_minor_pieces = self
                .get_piece_positions(colour)
                .iter()
                .filter(|&&pos| {
                    let kind = self[pos]
                        .get_piece()
                        .expect("Bit board should be valid")
                        .kind;
                    kind == PieceKind::Knight || kind == PieceKind::Bishop
                })
                .count()
                <= 1;
            is_end_game &= no_queen || one_or_less_minor_pieces;
        }
        is_end_game
    }

    pub fn get_positional_score(&self, mut pos: BoardPos) -> Score {
        let piece = self[pos]
            .get_piece()
            .expect("Should be calculating positional scores of non empty squares");
        let pst = match piece.kind {
            PieceKind::Rook => PieceKind::ROOK_PST,
            PieceKind::Pawn => PieceKind::PAWN_PST,
            PieceKind::Queen => PieceKind::QUEEN_PST,
            PieceKind::Bishop => PieceKind::BISHOP_PST,
            PieceKind::Knight => PieceKind::KNIGHT_PST,
            PieceKind::King => {
                if self.is_end_game() {
                    PieceKind::KING_PST_END_GAME
                } else {
                    PieceKind::KING_PST_MID_GAME
                }
            }
        };
        if piece.colour == Colour::White {
            pos = BoardPos::new_from_rc(7 - pos.get_row(), pos.get_column());
        }
        Score::new(pst[usize::from(pos)])
    }

    pub fn get_starting_squares() -> [Square; 64] {
        use Colour::*;
        use PieceKind::*;
        let backrank = [Rook, Knight, Bishop, Queen, King, Bishop, Knight, Rook];
        let mut board: [Square; 64] = [Square(None); 64];
        let mut place = |row: usize, column: usize, piece: PieceKind, colour: Colour| {
            board[row * 8 + column] = Square(Some(Piece {
                kind: piece,
                colour,
            }))
        };
        // Place black backrank
        for (column, &piece) in backrank.iter().enumerate() {
            place(0, column, piece, White)
        }
        // Place white backrank
        for (column, &piece) in backrank.iter().enumerate() {
            place(7, column, piece, Black)
        }
        // Place pawns
        for column in 0..8 {
            place(1, column, Pawn, White);
            place(6, column, Pawn, Black);
        }
        board
    }

    pub fn create_standard() -> Self {
        use Colour::*;
        use PieceKind::*;
        let backrank = [Rook, Knight, Bishop, Queen, King, Bishop, Knight, Rook];
        let mut board: [Square; 64] = [Square(None); 64];
        let mut place = |row: usize, column: usize, piece: PieceKind, colour: Colour| {
            board[row * 8 + column] = Square(Some(Piece {
                kind: piece,
                colour,
            }))
        };
        // Place black backrank
        for (column, &piece) in backrank.iter().enumerate() {
            place(0, column, piece, White)
        }
        // Place white backrank
        for (column, &piece) in backrank.iter().enumerate() {
            place(7, column, piece, Black)
        }
        // Place pawns
        for column in 0..8 {
            place(1, column, Pawn, White);
            place(6, column, Pawn, Black);
        }
        Board {
            squares: board,
            turn: ToMove::new(Colour::White),
            in_check: false,
            castle_rights: CastleRights {
                black: LongShortCastleRights::default(),
                white: LongShortCastleRights::default(),
            },
            en_passant_column: None,
            king_pos: KingPositions::default(),
            piece_bitboards: PieceBitBoards::default(),
            zobrist: Zobrist::new(),
            captured_piece: None,
            past_position_history: Vec::new(),
            half_move_clock_stack: Vec::new(),
            state_stack: Vec::new(),
            half_move_clock: 0,
        }
    }

    fn can_en_passant(&self, idx: BoardPos) -> bool {
        let pawn: Piece = match self[idx].get_piece() {
            None => return false,
            Some(piece) => piece,
        };
        if pawn.kind != PieceKind::Pawn || pawn.colour != self.turn.0 {
            return false;
        }
        if idx.get_row() != pawn.colour.get_en_passant_row() {
            return false;
        }
        if let Some(en_passant_column) = self.en_passant_column {
            if idx.get_column().abs_diff(en_passant_column) != 1 {
                return false;
            } else if self[match pawn.colour {
                Colour::White => BoardPos::try_move_up,
                Colour::Black => BoardPos::try_move_down,
            }(&BoardPos::new_from_rc(
                pawn.colour.get_en_passant_row(),
                en_passant_column,
            ))
            .expect("Should be valid as square behind en passant pawn")]
            .get_piece()
            .is_some()
            {
            }
        } else {
            return false;
        }
        true
    }

    pub fn move_en_passant_type(&self, mv: &Move) -> Option<EnPassantDirection> {
        if self[mv.from].get_piece()?.kind != PieceKind::Pawn {
            return None;
        }
        if self[mv.to].get_piece().is_none() {
            // no capture
            if mv.from.get_column() > mv.to.get_column() {
                // Diagonal move
                return Some(EnPassantDirection::Left);
            } else if mv.from.get_column() < mv.to.get_column() {
                return Some(EnPassantDirection::Right);
            } else {
                return None;
            }
        }
        None
    }

    pub fn move_castle_type(&self, mv: &Move) -> Option<CastleType> {
        //eprintln!("Checking if castle for move: {mv:?}");
        if self[mv.from].get_piece()?.kind != PieceKind::King {
            return None;
        }
        let to_column = mv.to.get_column();
        let from_column = mv.from.get_column();

        if to_column.abs_diff(from_column) != 2 {
            return None;
        }
        if to_column > from_column {
            Some(CastleType::Short)
        } else {
            Some(CastleType::Long)
        }
    }

    pub fn is_promotion_move(&self, mv: &Move) -> bool {
        if let Some(piece_to_move) = self[mv.from].get_piece() {
            mv.to.get_row() == piece_to_move.colour.get_promotion_row()
                && piece_to_move.kind == PieceKind::Pawn
        } else {
            // Invalid move
            false
        }
    }

    //pub fn make_legal_move(mut self, mv: LegalMove) -> (Self, GameState) {
    //    //eprintln!(
    //    //   "making legal move, board::make_legal_move, move: {mv:?}, colour moving:{:?}",
    //    //  self.get_turn()
    //    //);
    //    //eprintln!("Zobrist hash before: {:?}", self.get_zobrist_hash());
    //    let from = mv.0.from;
    //    let to = mv.0.to;
    //    let mut skip = false;
    //    let start = Instant::now();
    //    if let Square(Some(piece)) = self[from] {
    //        use Colour::*;
    //        use PieceKind::*;
    //        if self[to].get_piece().is_none() {
    //            // Reversible move
    //            self.half_move_clock += 1;
    //        } else {
    //            // Non reversible move, reset 50 move counter
    //            self.half_move_clock = 0;
    //        }
    //        match piece {
    //            Piece {
    //                kind: King,
    //                colour: White,
    //            } => {
    //                // Check for short castle white
    //                if to == BoardPos::G1 && from == BoardPos::E1 {
    //                    // Move rook
    //                    self.move_piece(BoardPos::H1, BoardPos::F1);
    //                } else if to.0 == 2 && from.0 == 4 {
    //                    // long castle white
    //                    // Move rook
    //                    self.move_piece(BoardPos::A1, BoardPos::D1);
    //                }
    //                self.king_pos.set(to, self.get_turn());
    //                // King moved, lose both side castle rights
    //                self.disable_castle_rights(self.get_turn(), CastleType::Long);
    //                self.disable_castle_rights(self.get_turn(), CastleType::Short);
    //            }
    //            Piece {
    //                kind: King,
    //                colour: Black,
    //            } => {
    //                // Check for short castle black
    //                if to == BoardPos::G8 && from == BoardPos::E8 {
    //                    // Move rook
    //                    self.move_piece(BoardPos::H8, BoardPos::F8);
    //                } else if to == BoardPos::C8 && from == BoardPos::E8 {
    //                    // long castle black
    //                    // Move rook
    //                    self.move_piece(BoardPos::A8, BoardPos::D8);
    //                }
    //                self.king_pos.set(to, self.get_turn());
    //                // King moved, lose both side castle rights
    //                self.disable_castle_rights(self.get_turn(), CastleType::Long);
    //                self.disable_castle_rights(self.get_turn(), CastleType::Short);
    //            }
    //            Piece { kind: Pawn, colour } => {
    //                let from_file = from.get_column();
    //                let to_file = to.get_column();
    //                // En passant: diagonal move but target square is empty
    //                if (to_file != from_file) && self[to].0.is_none() {
    //                    //eprintln!("Identified en passant move");
    //                    let captured_pawn_pos = match colour {
    //                        Black => to.0 + 8,
    //                        White => to.0 - 8,
    //                    };
    //                    self.zobrist.zobrist_hash ^= self.zobrist.table[captured_pawn_pos as usize]
    //                        [Zobrist::piece_to_idx(
    //                            self[BoardPos(captured_pawn_pos)]
    //                                .get_piece()
    //                                .expect("Should be a pawn since en passant"),
    //                        )];
    //                    self[BoardPos(captured_pawn_pos)] = sq!();
    //                    self.piece_bitboards.set(
    //                        self.get_turn().other_colour(),
    //                        captured_pawn_pos,
    //                        false,
    //                    );
    //                    // Reset fifty move rule counter as en passant captures
    //                    self.half_move_clock = 0;
    //                } else if (to.get_row(), colour) == (7, White)
    //                    || (to.get_row(), colour) == (0, Black)
    //                {
    //                    let kind =
    //                        mv.0.promotion_type
    //                            .expect("No promotion_type given for move");

    //                    let piece_moved =
    //                        self[from].get_piece().expect("Should exist for legal move");
    //                    // Xor piece zobrist of starting square
    //                    self.zobrist.zobrist_hash ^= self.zobrist.table[usize::from(from)]
    //                        [Zobrist::piece_to_idx(piece_moved)];
    //                    // Check if capturing, if so remove zobrist of caputured piece
    //                    if let Some(piece) = self[to].get_piece() {
    //                        self.zobrist.zobrist_hash ^=
    //                            self.zobrist.table[usize::from(to)][Zobrist::piece_to_idx(piece)]
    //                    }
    //                    // Xor promoted piece zobrist of target square
    //                    self.zobrist.zobrist_hash ^= self.zobrist.table[usize::from(to)]
    //                        [Zobrist::piece_to_idx(Piece { kind, colour })];

    //                    self[to] = Square(Some(Piece { kind, colour }));
    //                    self[from] = sq!();
    //                    self.piece_bitboards.move_bit(self.get_turn(), from, to);
    //                    skip = true;
    //                }
    //            }
    //            Piece {
    //                kind: PieceKind::Rook,
    //                colour,
    //            } => {
    //                // check if moving from a1/8 or h1/8 squares if so remove appropriate castling
    //                // rights
    //                let a_rook_move_from_starting_square = match colour {
    //                    Colour::Black => from == BoardPos::A8,
    //                    Colour::White => from == BoardPos::A1,
    //                };
    //                let h_rook_move_from_starting_square = match colour {
    //                    Colour::Black => from == BoardPos::H8,
    //                    Colour::White => from == BoardPos::H1,
    //                };
    //                if a_rook_move_from_starting_square {
    //                    self.disable_castle_rights(colour, CastleType::Long);
    //                }

    //                if h_rook_move_from_starting_square {
    //                    self.disable_castle_rights(colour, CastleType::Short);
    //                }
    //            }
    //            _ => {}
    //        }
    //        if !skip {
    //            if let Some(Piece {
    //                kind: PieceKind::Rook,
    //                colour,
    //            }) = self[to].get_piece()
    //            {
    //                // Check if capturing rook if so update castle rights
    //                match colour {
    //                    Colour::Black => {
    //                        if to == BoardPos::A8 {
    //                            self.disable_castle_rights(colour, CastleType::Long);
    //                        } else if to == BoardPos::H8 {
    //                            self.disable_castle_rights(colour, CastleType::Short);
    //                        }
    //                    }

    //                    Colour::White => {
    //                        if to == BoardPos::A1 {
    //                            self.disable_castle_rights(colour, CastleType::Long);
    //                        } else if to == BoardPos::H1 {
    //                            self.disable_castle_rights(colour, CastleType::Short);
    //                        }
    //                    }
    //                }
    //            }
    //            self.move_piece(from, to);
    //            //self[to] = Square(Some(piece));
    //            //self[from] = sq!();
    //            //self.piece_bitboards.move_bit(self.get_turn(), from, to);
    //        }
    //    } else {
    //        panic!("Legal move on non existant square");
    //    }
    //    let duration = start.elapsed();
    //    eprintln!("time to move special move pieces: {duration:?}");
    //    let mut game_state: GameState = GameState::Ongoing;
    //    //eprintln!("board::make_legal_move updating in check");
    //    //eprintln!(
    //    //    "king positions: {:?}; other colour: {:?}",
    //    //    self.king_pos,
    //    //    self.get_turn().other_colour()
    //    //);
    //    //
    //    let start = Instant::now();
    //    self.in_check = !self
    //        .attacking_squares(self.king_pos.get(self.get_turn().other_colour()))
    //        .is_empty();
    //    let duration = start.elapsed();
    //    eprintln!("time to calc in_check: {duration:?}");
    //    //eprintln!("In check calculated to be: {:?}", self.in_check);

    //    self.next_turn();
    //    self.last_move = Some(mv);
    //    let start = Instant::now();
    //    self.update_en_passant(mv);
    //    let duration = start.elapsed();
    //    eprintln!("time to update en passant: {duration:?}");

    //    let start = Instant::now();
    //    // Testing for invalid bitboards, TODO remove
    //    for (pos, square) in self.squares.iter().enumerate() {
    //        if let Some(piece) = square.get_piece() {
    //            if !self.piece_bitboards.get(piece.colour, pos as u8) {
    //                panic!("Invalid bitboard detected, last_move: {:?}, pos of mismatch{pos:?}, expected piece{piece:?} got false instead", self.last_move);
    //            }
    //        } else if self.piece_bitboards.get(Colour::Black, pos as u8)
    //            || self.piece_bitboards.get(Colour::White, pos as u8)
    //        {
    //            panic!("Invalid bitboard detected, last_move: {:?}, pos of mismatch{pos:?}, expected false got true instead", self.last_move);
    //        }
    //    }
    //    let duration = start.elapsed();
    //    eprintln!("time to calc invalid bitboard {duration:?}");

    //    if self.half_move_clock >= 50 {
    //        game_state = GameState::Draw(DrawReason::FiftyMoveRule);
    //    }
    //    let new_position = PastPosition {
    //        bitboards: self.piece_bitboards,
    //        castle_right: self.castle_rights,
    //        last_move: self.last_move,
    //    };

    //    let start = Instant::now();
    //    self.past_position_hash_map
    //        .entry(new_position)
    //        .and_modify(|counter| {
    //            *counter += 1;
    //            if *counter >= 3 {
    //                game_state = GameState::Draw(DrawReason::ThreeFoldRepetition);
    //            }
    //        })
    //        .or_insert(1);
    //    let duration = start.elapsed();
    //    eprintln!("time to calc three fold repetition: {duration:?}");
    //    //eprintln!("checking if checkmate");

    //    let start = Instant::now();
    //    if self.is_checkmate(self.get_turn()) {
    //        game_state = GameState::CheckMate {
    //            winner: self.get_turn().other_colour(),
    //        };
    //    }
    //    let duration = start.elapsed();
    //    eprintln!("time to check for checkmate: {duration:?}");

    //    //eprintln!("checking if stalemate");

    //    let start = Instant::now();
    //    if self.is_stalemate(self.get_turn()) {
    //        game_state = GameState::Draw(DrawReason::Stalemate);
    //    }
    //    let duration = start.elapsed();
    //    eprintln!("time to check for stalemate: {duration:?}");

    //    //eprintln!("checking if InsufficientMaterial");
    //    let start = Instant::now();
    //    if self.is_insuffient_material() {
    //        game_state = GameState::Draw(DrawReason::InsufficientMaterial);
    //    }

    //    let duration = start.elapsed();
    //    eprintln!("time to check for insufficient material: {duration:?}");
    //    //eprintln!("END OF MAKE_LEGAL_MOVE");

    //    (self, game_state)
    //}

    pub fn make_legal_move_non_consuming(&mut self, mv: LegalMove) -> GameState {
        //eprintln!(
        //   "making legal move, board::make_legal_move, move: {mv:?}, colour moving:{:?}",
        //  self.get_turn()
        //);
        //eprintln!("Zobrist hash before: {:?}", self.get_zobrist_hash());
        let from = mv.0.from;
        let to = mv.0.to;
        let mut skip = false;
        if let Square(Some(piece)) = self[from] {
            use Colour::*;
            use PieceKind::*;
            if let Some(piece) = self[to].get_piece() {
                // Non reversible move, reset 50 move counter
                self.half_move_clock = 0;
                self.captured_piece = Some(piece);
            } else {
                // Reversible move
                self.half_move_clock += 1;
                self.captured_piece = None;
            }
            self.half_move_clock_stack.push(self.half_move_clock);
            match piece {
                Piece {
                    kind: King,
                    colour: White,
                } => {
                    // Check for short castle white
                    if to == BoardPos::G1 && from == BoardPos::E1 {
                        // Move rook
                        self.move_piece(BoardPos::H1, BoardPos::F1);
                    } else if to.0 == 2 && from.0 == 4 {
                        // long castle white
                        // Move rook
                        self.move_piece(BoardPos::A1, BoardPos::D1);
                    }
                    self.king_pos.set(to, self.get_turn());
                    // King moved, lose both side castle rights
                    self.disable_castle_rights(self.get_turn(), CastleType::Long);
                    self.disable_castle_rights(self.get_turn(), CastleType::Short);
                }
                Piece {
                    kind: King,
                    colour: Black,
                } => {
                    // Check for short castle black
                    if to == BoardPos::G8 && from == BoardPos::E8 {
                        // Move rook
                        self.move_piece(BoardPos::H8, BoardPos::F8);
                    } else if to == BoardPos::C8 && from == BoardPos::E8 {
                        // long castle black
                        // Move rook
                        self.move_piece(BoardPos::A8, BoardPos::D8);
                    }
                    self.king_pos.set(to, self.get_turn());
                    // King moved, lose both side castle rights
                    self.disable_castle_rights(self.get_turn(), CastleType::Long);
                    self.disable_castle_rights(self.get_turn(), CastleType::Short);
                }
                Piece { kind: Pawn, colour } => {
                    let from_file = from.get_column();
                    let to_file = to.get_column();
                    // En passant: diagonal move but target square is empty
                    if (to_file != from_file) && self[to].0.is_none() {
                        //eprintln!("Identified en passant move");
                        let captured_pawn_pos = match colour {
                            Black => to.0 + 8,
                            White => to.0 - 8,
                        };
                        self.zobrist.zobrist_hash ^= self.zobrist.table[captured_pawn_pos as usize]
                            [Zobrist::piece_to_idx(
                                self[BoardPos(captured_pawn_pos)]
                                    .get_piece()
                                    .expect("Should be a pawn since en passant"),
                            )];
                        self[BoardPos(captured_pawn_pos)] = sq!();
                        self.piece_bitboards.set(
                            self.get_turn().other_colour(),
                            captured_pawn_pos,
                            false,
                        );
                        // Reset fifty move rule counter as en passant captures
                        self.half_move_clock = 0;
                    } else if (to.get_row(), colour) == (7, White)
                        || (to.get_row(), colour) == (0, Black)
                    {
                        let kind =
                            mv.0.promotion_type
                                .expect("No promotion_type given for move");

                        let piece_moved =
                            self[from].get_piece().expect("Should exist for legal move");
                        // Xor piece zobrist of starting square
                        self.zobrist.zobrist_hash ^= self.zobrist.table[usize::from(from)]
                            [Zobrist::piece_to_idx(piece_moved)];
                        // Check if capturing, if so remove zobrist of caputured piece
                        if let Some(piece) = self[to].get_piece() {
                            self.zobrist.zobrist_hash ^=
                                self.zobrist.table[usize::from(to)][Zobrist::piece_to_idx(piece)]
                        }
                        // Xor promoted piece zobrist of target square
                        self.zobrist.zobrist_hash ^= self.zobrist.table[usize::from(to)]
                            [Zobrist::piece_to_idx(Piece { kind, colour })];

                        self[to] = Square(Some(Piece { kind, colour }));
                        self[from] = sq!();
                        self.piece_bitboards.move_bit(self.get_turn(), from, to);
                        skip = true;
                    }
                }
                Piece {
                    kind: PieceKind::Rook,
                    colour,
                } => {
                    // check if moving from a1/8 or h1/8 squares if so remove appropriate castling
                    // rights
                    let a_rook_move_from_starting_square = match colour {
                        Colour::Black => from == BoardPos::A8,
                        Colour::White => from == BoardPos::A1,
                    };
                    let h_rook_move_from_starting_square = match colour {
                        Colour::Black => from == BoardPos::H8,
                        Colour::White => from == BoardPos::H1,
                    };
                    if a_rook_move_from_starting_square {
                        self.disable_castle_rights(colour, CastleType::Long);
                    }

                    if h_rook_move_from_starting_square {
                        self.disable_castle_rights(colour, CastleType::Short);
                    }
                }
                _ => {}
            }
            if !skip {
                if let Some(Piece {
                    kind: PieceKind::Rook,
                    colour,
                }) = self[to].get_piece()
                {
                    // Check if capturing rook if so update castle rights
                    match colour {
                        Colour::Black => {
                            if to == BoardPos::A8 {
                                self.disable_castle_rights(colour, CastleType::Long);
                            } else if to == BoardPos::H8 {
                                self.disable_castle_rights(colour, CastleType::Short);
                            }
                        }

                        Colour::White => {
                            if to == BoardPos::A1 {
                                self.disable_castle_rights(colour, CastleType::Long);
                            } else if to == BoardPos::H1 {
                                self.disable_castle_rights(colour, CastleType::Short);
                            }
                        }
                    }
                }
                self.move_piece(from, to);
                //self[to] = Square(Some(piece));
                //self[from] = sq!();
                //self.piece_bitboards.move_bit(self.get_turn(), from, to);
            }
        } else {
            panic!("Legal move on non existant square");
        }
        let mut game_state: GameState = GameState::Ongoing;
        //eprintln!("board::make_legal_move updating in check");
        //eprintln!(
        //    "king positions: {:?}; other colour: {:?}",
        //    self.king_pos,
        //    self.get_turn().other_colour()
        //);
        self.in_check = !self
            .attacking_squares(self.king_pos.get(self.get_turn().other_colour()))
            .is_empty();
        //eprintln!("In check calculated to be: {:?}", self.in_check);
        self.next_turn();
        self.update_en_passant(mv);

        // Testing for invalid bitboards, TODO remove
        for (pos, square) in self.squares.iter().enumerate() {
            if let Some(piece) = square.get_piece() {
                if !self.piece_bitboards.get(piece.colour, pos as u8) {
                    panic!("Invalid bitboard detected, last_move: {:?}, pos of mismatch{pos:?}, expected piece{piece:?} got false instead", mv);
                }
            } else if self.piece_bitboards.get(Colour::Black, pos as u8)
                || self.piece_bitboards.get(Colour::White, pos as u8)
            {
                panic!("Invalid bitboard detected, last_move: {:?}, pos of mismatch{pos:?}, expected false got true instead", mv);
            }
        }

        if self.half_move_clock >= 50 {
            game_state = GameState::Draw(DrawReason::FiftyMoveRule);
        }
        let new_position = PastPosition {
            bitboards: self.piece_bitboards,
            castle_right: self.castle_rights,
            last_move: self.last_move,
        };
        self.past_position_hash_map
            .entry(new_position)
            .and_modify(|counter| {
                *counter += 1;
                if *counter >= 3 {
                    game_state = GameState::Draw(DrawReason::ThreeFoldRepetition);
                }
            })
            .or_insert(1);
        //eprintln!("checking if checkmate");
        if self.is_checkmate(self.get_turn()) {
            game_state = GameState::CheckMate {
                winner: self.get_turn().other_colour(),
            };
        }

        //eprintln!("checking if stalemate");
        if self.is_stalemate(self.get_turn()) {
            game_state = GameState::Draw(DrawReason::Stalemate);
        }

        //eprintln!("checking if InsufficientMaterial");
        if self.is_insuffient_material() {
            game_state = GameState::Draw(DrawReason::InsufficientMaterial);
        }
        //eprintln!("END OF MAKE_LEGAL_MOVE");

        game_state
    }

    pub fn unmake_legal_move_non_consuming(&mut self, mv: LegalMove) -> GameState {
        //eprintln!(
        //   "making legal move, board::make_legal_move, move: {mv:?}, colour moving:{:?}",
        //  self.get_turn()
        //);
        //eprintln!("Zobrist hash before: {:?}", self.get_zobrist_hash());
        let from = mv.0.from;
        let to = mv.0.to;
        let mut skip = false;
        if let Square(Some(piece)) = self[from] {
            use Colour::*;
            use PieceKind::*;
            if let Some(piece) = self[to].get_piece() {
                // Non reversible move, reset 50 move counter
                self.half_move_clock = 0;
                self.captured_piece = Some(piece);
            } else {
                // Reversible move
                self.half_move_clock += 1;
                self.captured_piece = None;
            }
            match piece {
                Piece {
                    kind: King,
                    colour: White,
                } => {
                    // Check for short castle white
                    if to == BoardPos::G1 && from == BoardPos::E1 {
                        // Move rook
                        self.move_piece(BoardPos::H1, BoardPos::F1);
                    } else if to.0 == 2 && from.0 == 4 {
                        // long castle white
                        // Move rook
                        self.move_piece(BoardPos::A1, BoardPos::D1);
                    }
                    self.king_pos.set(to, self.get_turn());
                    // King moved, lose both side castle rights
                    self.disable_castle_rights(self.get_turn(), CastleType::Long);
                    self.disable_castle_rights(self.get_turn(), CastleType::Short);
                }
                Piece {
                    kind: King,
                    colour: Black,
                } => {
                    // Check for short castle black
                    if to == BoardPos::G8 && from == BoardPos::E8 {
                        // Move rook
                        self.move_piece(BoardPos::H8, BoardPos::F8);
                    } else if to == BoardPos::C8 && from == BoardPos::E8 {
                        // long castle black
                        // Move rook
                        self.move_piece(BoardPos::A8, BoardPos::D8);
                    }
                    self.king_pos.set(to, self.get_turn());
                    // King moved, lose both side castle rights
                    self.disable_castle_rights(self.get_turn(), CastleType::Long);
                    self.disable_castle_rights(self.get_turn(), CastleType::Short);
                }
                Piece { kind: Pawn, colour } => {
                    let from_file = from.get_column();
                    let to_file = to.get_column();
                    // En passant: diagonal move but target square is empty
                    if (to_file != from_file) && self[to].0.is_none() {
                        //eprintln!("Identified en passant move");
                        let captured_pawn_pos = match colour {
                            Black => to.0 + 8,
                            White => to.0 - 8,
                        };
                        self.zobrist.zobrist_hash ^= self.zobrist.table[captured_pawn_pos as usize]
                            [Zobrist::piece_to_idx(
                                self[BoardPos(captured_pawn_pos)]
                                    .get_piece()
                                    .expect("Should be a pawn since en passant"),
                            )];
                        self[BoardPos(captured_pawn_pos)] = sq!();
                        self.piece_bitboards.set(
                            self.get_turn().other_colour(),
                            captured_pawn_pos,
                            false,
                        );
                        // Reset fifty move rule counter as en passant captures
                        self.half_move_clock = 0;
                    } else if (to.get_row(), colour) == (7, White)
                        || (to.get_row(), colour) == (0, Black)
                    {
                        let kind =
                            mv.0.promotion_type
                                .expect("No promotion_type given for move");

                        let piece_moved =
                            self[from].get_piece().expect("Should exist for legal move");
                        // Xor piece zobrist of starting square
                        self.zobrist.zobrist_hash ^= self.zobrist.table[usize::from(from)]
                            [Zobrist::piece_to_idx(piece_moved)];
                        // Check if capturing, if so remove zobrist of caputured piece
                        if let Some(piece) = self[to].get_piece() {
                            self.zobrist.zobrist_hash ^=
                                self.zobrist.table[usize::from(to)][Zobrist::piece_to_idx(piece)]
                        }
                        // Xor promoted piece zobrist of target square
                        self.zobrist.zobrist_hash ^= self.zobrist.table[usize::from(to)]
                            [Zobrist::piece_to_idx(Piece { kind, colour })];

                        self[to] = Square(Some(Piece { kind, colour }));
                        self[from] = sq!();
                        self.piece_bitboards.move_bit(self.get_turn(), from, to);
                        skip = true;
                    }
                }
                Piece {
                    kind: PieceKind::Rook,
                    colour,
                } => {
                    // check if moving from a1/8 or h1/8 squares if so remove appropriate castling
                    // rights
                    let a_rook_move_from_starting_square = match colour {
                        Colour::Black => from == BoardPos::A8,
                        Colour::White => from == BoardPos::A1,
                    };
                    let h_rook_move_from_starting_square = match colour {
                        Colour::Black => from == BoardPos::H8,
                        Colour::White => from == BoardPos::H1,
                    };
                    if a_rook_move_from_starting_square {
                        self.disable_castle_rights(colour, CastleType::Long);
                    }

                    if h_rook_move_from_starting_square {
                        self.disable_castle_rights(colour, CastleType::Short);
                    }
                }
                _ => {}
            }
            if !skip {
                if let Some(Piece {
                    kind: PieceKind::Rook,
                    colour,
                }) = self[to].get_piece()
                {
                    // Check if capturing rook if so update castle rights
                    match colour {
                        Colour::Black => {
                            if to == BoardPos::A8 {
                                self.disable_castle_rights(colour, CastleType::Long);
                            } else if to == BoardPos::H8 {
                                self.disable_castle_rights(colour, CastleType::Short);
                            }
                        }

                        Colour::White => {
                            if to == BoardPos::A1 {
                                self.disable_castle_rights(colour, CastleType::Long);
                            } else if to == BoardPos::H1 {
                                self.disable_castle_rights(colour, CastleType::Short);
                            }
                        }
                    }
                }
                self.move_piece(from, to);
                //self[to] = Square(Some(piece));
                //self[from] = sq!();
                //self.piece_bitboards.move_bit(self.get_turn(), from, to);
            }
        } else {
            panic!("Legal move on non existant square");
        }
        let mut game_state: GameState = GameState::Ongoing;
        //eprintln!("board::make_legal_move updating in check");
        //eprintln!(
        //    "king positions: {:?}; other colour: {:?}",
        //    self.king_pos,
        //    self.get_turn().other_colour()
        //);
        self.in_check = !self
            .attacking_squares(self.king_pos.get(self.get_turn().other_colour()))
            .is_empty();
        //eprintln!("In check calculated to be: {:?}", self.in_check);
        self.next_turn();
        self.last_move = Some(mv);
        self.update_en_passant(mv);

        // Testing for invalid bitboards, TODO remove
        for (pos, square) in self.squares.iter().enumerate() {
            if let Some(piece) = square.get_piece() {
                if !self.piece_bitboards.get(piece.colour, pos as u8) {
                    panic!("Invalid bitboard detected, last_move: {:?}, pos of mismatch{pos:?}, expected piece{piece:?} got false instead", self.last_move);
                }
            } else if self.piece_bitboards.get(Colour::Black, pos as u8)
                || self.piece_bitboards.get(Colour::White, pos as u8)
            {
                panic!("Invalid bitboard detected, last_move: {:?}, pos of mismatch{pos:?}, expected false got true instead", self.last_move);
            }
        }

        if self.half_move_clock >= 50 {
            game_state = GameState::Draw(DrawReason::FiftyMoveRule);
        }
        let new_position = PastPosition {
            bitboards: self.piece_bitboards,
            castle_right: self.castle_rights,
            last_move: self.last_move,
        };
        self.past_position_hash_map
            .entry(new_position)
            .and_modify(|counter| {
                *counter += 1;
                if *counter >= 3 {
                    game_state = GameState::Draw(DrawReason::ThreeFoldRepetition);
                }
            })
            .or_insert(1);
        //eprintln!("checking if checkmate");
        if self.is_checkmate(self.get_turn()) {
            game_state = GameState::CheckMate {
                winner: self.get_turn().other_colour(),
            };
        }

        //eprintln!("checking if stalemate");
        if self.is_stalemate(self.get_turn()) {
            game_state = GameState::Draw(DrawReason::Stalemate);
        }

        //eprintln!("checking if InsufficientMaterial");
        if self.is_insuffient_material() {
            game_state = GameState::Draw(DrawReason::InsufficientMaterial);
        }
        //eprintln!("END OF MAKE_LEGAL_MOVE");

        game_state
    }

    fn test_make_legal_move(mut self, mv: Move) -> Self {
        //eprintln!("attempting to make test move, board::make_legal_move, move: {mv:?}, colour moving:{:?}", self.get_turn());
        let from = mv.from;
        let to = mv.to;
        let mut skip = false;
        if let Square(Some(piece)) = self[from] {
            use Colour::*;
            use PieceKind::*;
            if self[to].get_piece().is_none() {
                // Reversible move
                self.half_move_clock += 1;
            } else {
                // Non reversible move, reset 50 move counter
                self.half_move_clock = 0;
            }
            match piece {
                Piece {
                    kind: King,
                    colour: White,
                } => {
                    // Check for short castle white
                    if to == BoardPos::G1 && from == BoardPos::E1 {
                        // Move rook
                        self[BoardPos::F1] = sq!(Rook, White);
                        self[BoardPos::H1] = sq!();
                        self.piece_bitboards
                            .move_bit(self.get_turn(), BoardPos::H1, BoardPos::F1);
                    } else if to.0 == 2 && from.0 == 4 {
                        // long castle white
                        // Move rook
                        self[BoardPos::D1] = sq!(Rook, White);
                        self[BoardPos::A1] = sq!();
                        self.piece_bitboards
                            .move_bit(self.get_turn(), BoardPos::A1, BoardPos::D1);
                    }
                    self.king_pos.set(to, self.get_turn());
                    // King moved, lose both side castle rights
                    self.castle_rights
                        .set(self.get_turn(), CastleType::Long, false);
                    self.castle_rights
                        .set(self.get_turn(), CastleType::Short, false);
                }
                Piece {
                    kind: King,
                    colour: Black,
                } => {
                    // Check for short castle black
                    if to == BoardPos::G8 && from == BoardPos::E8 {
                        // Move rook
                        self[BoardPos::F8] = sq!(Rook, Black);
                        self[BoardPos::H8] = sq!();
                        self.piece_bitboards
                            .move_bit(self.get_turn(), BoardPos::H8, BoardPos::F8);
                    } else if to == BoardPos::C8 && from == BoardPos::E8 {
                        // long castle black
                        // Move rook
                        self[BoardPos::D8] = sq!(Rook, Black);
                        self[BoardPos::A8] = sq!();
                        self.piece_bitboards
                            .move_bit(self.get_turn(), BoardPos::A8, BoardPos::D8);
                    }
                    self.king_pos.set(to, self.get_turn());
                    // King moved, lose both side castle rights
                    self.castle_rights
                        .set(self.get_turn(), CastleType::Long, false);
                    self.castle_rights
                        .set(self.get_turn(), CastleType::Short, false);
                }
                Piece { kind: Pawn, colour } => {
                    let from_file = from.get_column();
                    let to_file = to.get_column();
                    // En passant: diagonal move but target square is empty
                    if (to_file != from_file) && self[to].0.is_none() {
                        //eprintln!("Identified en passant move");
                        let captured_pawn_pos = match colour {
                            Black => to.0 + 8,
                            White => to.0 - 8,
                        };
                        self[BoardPos(captured_pawn_pos)] = sq!();
                        self.piece_bitboards.set(
                            self.get_turn().other_colour(),
                            captured_pawn_pos,
                            false,
                        );
                        // Reset fifty move rule counter as en passant captures
                        // but target square is empty
                        self.half_move_clock = 0;
                    } else if (to.get_row(), colour) == (7, White)
                        || (to.get_row(), colour) == (0, Black)
                    {
                        let kind = mv.promotion_type.expect("No promotion_type given for move");
                        self[to] = Square(Some(Piece { kind, colour }));
                        self[from] = sq!();
                        self.piece_bitboards.move_bit(self.get_turn(), from, to);
                        skip = true;
                    }
                }
                _ => {}
            }
            if !skip {
                self[to] = Square(Some(piece));
                self[from] = sq!();
                self.piece_bitboards.move_bit(self.get_turn(), from, to);
            }
        } else {
            panic!("Legal move on non existant square");
        }
        // TODO update castle rights
        //eprintln!("board::test_make_legal_move updating in check");
        //eprintln!(
        //    "king positions: {:?}; other colour: {:?}",
        //    self.king_pos,
        //    self.get_turn().other_colour()
        //);
        self.in_check = !self
            .attacking_squares(self.king_pos.get(self.get_turn().other_colour()))
            .is_empty();
        //eprintln!("In check calculated to be: {:?}", self.in_check);
        self.next_turn();
        self.last_move = Some(LegalMove(mv));
        // Check for 50 move rule draw
        //eprintln!("END OF test_make_legal_move");
        self
    }

    fn pseudolegal_movable_squares(&self, idx: BoardPos) -> Vec<BoardPos> {
        //eprintln!("finding pseudolegal_movable_squares for piece with idx {idx:?}");
        let search_movable_squares =
            |shift: &dyn Fn(&BoardPos) -> Option<BoardPos>, vec: &mut Vec<BoardPos>| {
                if let Some(possible_board_pos) = shift(&idx) {
                    if let Some(Piece { kind, colour }) = self[possible_board_pos].get_piece() {
                        if colour != self.get_turn() {
                            vec.push(possible_board_pos);
                        }
                    } else {
                        vec.push(possible_board_pos);
                    }
                }
            };
        // Closure to continue searching and adding movable squares in a direction according to
        // a function
        let repeated_search_movable_squares =
            |shift: &dyn Fn(&BoardPos) -> Option<BoardPos>, vec: &mut Vec<BoardPos>| {
                let mut considering_idx = idx;
                while let Some(possible_board_pos) = shift(&considering_idx) {
                    ////eprintln!("possible board pos in repeated search: {possible_board_pos:?}");
                    if let Square(Some(piece)) = self[possible_board_pos] {
                        // If moving into squares with ally pieces, stop searching
                        if piece.get_colour() == *self.turn {
                            break;
                        } else {
                            // If moving into square with enemy piece, add that postition then
                            // stop searching
                            vec.push(possible_board_pos);
                            break;
                        }
                    }
                    vec.push(possible_board_pos);
                    considering_idx = possible_board_pos;
                }
            };
        let mut vec: Vec<BoardPos> = Vec::new();
        let piece_kind = self[idx]
            .get_piece()
            .expect("Cannot call board::movable_squares on an empty square")
            .get_kind();
        let piece_colour = self[idx]
            .get_piece()
            .expect("Cannot call board::movable_squares on an empty square")
            .get_colour();
        let move_fns = piece_kind.get_move_functions();
        match piece_kind {
            PieceKind::Rook => {
                for shift in move_fns {
                    repeated_search_movable_squares(shift.deref(), &mut vec);
                }
            }
            PieceKind::Bishop => {
                for shift in move_fns {
                    repeated_search_movable_squares(shift.deref(), &mut vec);
                }
            }
            PieceKind::Queen => {
                for shift in move_fns {
                    repeated_search_movable_squares(shift.deref(), &mut vec);
                }
            }
            PieceKind::King => {
                // Check movements
                for shift in move_fns {
                    search_movable_squares(shift.deref(), &mut vec)
                }
                // Check if can castle, and if so add the positions
                if !self.in_check {
                    let mut can_long_castle = self.has_castle_rights(CastleType::Long);
                    let offset = match self.get_turn() {
                        Colour::White => BoardPos(0),
                        Colour::Black => BoardPos(56),
                    };
                    for idx in [BoardPos::B1, BoardPos::C1, BoardPos::D1] {
                        if self[idx + offset].get_piece().is_some() {
                            can_long_castle = false;
                        }
                    }
                    if let Some(piece) = self[BoardPos::A1 + offset].get_piece() {
                        // Make sure rook is there
                        if piece.kind != PieceKind::Rook || piece.colour != piece_colour {
                            can_long_castle = false;
                        }
                    }
                    if can_long_castle {
                        vec.push(BoardPos::C1 + offset);
                    }
                    let mut can_short_castle = self.has_castle_rights(CastleType::Short);
                    for idx in [BoardPos::F1, BoardPos::G1] {
                        if self[idx + offset].get_piece().is_some() {
                            can_short_castle = false;
                        }
                    }
                    if let Some(piece) = self[BoardPos::H1 + offset].get_piece() {
                        // Make sure rook is there
                        if piece.kind != PieceKind::Rook || piece.colour != piece_colour {
                            can_short_castle = false;
                        }
                    }
                    if can_short_castle {
                        vec.push(BoardPos::G1 + offset);
                    }
                }
            }
            PieceKind::Knight => {
                for shift in move_fns {
                    search_movable_squares(shift.deref(), &mut vec);
                }
            }
            PieceKind::Pawn => {
                let pawn_search_movable_squares =
                    |vertical_shift: &dyn Fn(&BoardPos) -> Option<BoardPos>,
                     diag_shifts: &[&dyn Fn(&BoardPos) -> Option<BoardPos>; 2],
                     vec: &mut Vec<BoardPos>| {
                        if let Some(possible_board_pos) = vertical_shift(&idx) {
                            if self[possible_board_pos].get_piece().is_none() {
                                vec.push(possible_board_pos);
                            }
                        }
                        for &shift in diag_shifts {
                            if let Some(possible_board_pos) = shift(&idx) {
                                if let Some(Piece { kind, colour }) =
                                    self[possible_board_pos].get_piece()
                                {
                                    if colour != piece_colour {
                                        vec.push(possible_board_pos);
                                    }
                                }
                            }
                        }
                    };
                //Check if starting row
                let mut vert_movement: &dyn Fn(&BoardPos) -> Option<BoardPos>;
                let diagonal_movements: &[&dyn Fn(&BoardPos) -> Option<BoardPos>; 2] =
                    match piece_colour {
                        Colour::Black => &[
                            &BoardPos::try_move_diag_south_east,
                            &BoardPos::try_move_diag_south_west,
                        ],
                        Colour::White => &[
                            &BoardPos::try_move_diag_north_east,
                            &BoardPos::try_move_diag_north_west,
                        ],
                    };
                vert_movement = match piece_colour {
                    Colour::Black => &BoardPos::try_move_down,
                    Colour::White => &BoardPos::try_move_up,
                };
                if idx.get_row() == piece_colour.get_starting_pawn_row() {
                    vert_movement = match piece_colour {
                        Colour::Black => &BoardPos::try_move_down,
                        Colour::White => &BoardPos::try_move_up,
                    };
                    let one_forward_pos = vert_movement(&idx)
                        .expect("should be able to move forwards as pawn from starting row");
                    let two_forward_pos = vert_movement(&one_forward_pos).expect(
                        "should be able to move forwards 2 spaces as pawn from starting row",
                    );
                    if self[two_forward_pos].0.is_none() && self[one_forward_pos].0.is_none() {
                        // If starting row pawn and forwand 2 positions are empty, add move forward
                        // 2 squares to possible moves positions
                        vec.push(two_forward_pos);
                    }
                }
                pawn_search_movable_squares(&vert_movement, diagonal_movements, &mut vec);
                if self.can_en_passant(idx) {
                    if idx.get_column()
                        > self
                            .en_passant_column
                            .expect("Should exist since can en passant")
                    {
                        match piece_colour {
                            Colour::Black => vec.push(
                                idx.try_move_diag_south_west()
                                    .expect("Should be valid since can en passant"),
                            ),
                            Colour::White => vec.push(
                                idx.try_move_diag_north_west()
                                    .expect("Should be valid since can en passant"),
                            ),
                        }
                    } else {
                        match piece_colour {
                            Colour::Black => vec.push(
                                idx.try_move_diag_south_east()
                                    .expect("Should be valid since can en passant"),
                            ),
                            Colour::White => vec.push(
                                idx.try_move_diag_north_east()
                                    .expect("Should be valid since can en passant"),
                            ),
                        }
                    }
                }
            }
        }
        vec
    }

    fn attacking_squares(&self, idx: BoardPos) -> Vec<BoardPos> {
        //eprintln!("Findind attacking squares for piece with idx: {idx:?}");
        let piece_colour = self[idx]
            .0
            .expect("should be finding attacking squares for non-empty square")
            .colour;
        let other_colour = piece_colour.other_colour();
        let mut attacking_positions: Vec<BoardPos> = Vec::new();
        let directional_move_fns = PieceKind::Queen.get_move_functions();
        let kinght_move_fns = PieceKind::Knight.get_move_functions();
        for shift in directional_move_fns {
            let mut search_depth: usize = 0;
            let mut try_pos = idx;
            while let Some(possible_board_pos) = shift(&try_pos) {
                search_depth += 1;
                if let Square(Some(searched_piece)) = self[possible_board_pos] {
                    // If moving into squares with ally pieces, stop searching
                    if searched_piece.get_colour() == piece_colour {
                        break;
                    } else {
                        // If find square with enemy piece, add that postition if the piece can
                        // attack the piece then
                        // stop searching in that direction
                        match searched_piece.kind {
                            PieceKind::Rook => {
                                if idx.is_in_same_column_or_row(possible_board_pos) {
                                    attacking_positions.push(possible_board_pos);
                                }
                            }
                            PieceKind::Bishop => {
                                if idx.is_in_same_diagonal(possible_board_pos) {
                                    attacking_positions.push(possible_board_pos);
                                }
                            }
                            PieceKind::Queen => {
                                if idx.is_in_same_column_or_row(possible_board_pos)
                                    || idx.is_in_same_diagonal(possible_board_pos)
                                {
                                    attacking_positions.push(possible_board_pos);
                                }
                            }
                            PieceKind::King => {
                                if (idx.is_in_same_column_or_row(possible_board_pos)
                                    || idx.is_in_same_diagonal(possible_board_pos))
                                    && search_depth == 1
                                {
                                    attacking_positions.push(possible_board_pos);
                                }
                            }
                            PieceKind::Pawn => {
                                if search_depth == 1 && idx.is_in_same_diagonal(possible_board_pos)
                                {
                                    match other_colour {
                                        Colour::Black => {
                                            if idx.get_row() < possible_board_pos.get_row() {
                                                attacking_positions.push(possible_board_pos);
                                            }
                                        }
                                        Colour::White => {
                                            if idx.get_row() > possible_board_pos.get_row() {
                                                attacking_positions.push(possible_board_pos);
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                        break;
                    }
                }
                try_pos = possible_board_pos;
            }
        }
        // now check knight attackable squares
        for shift in kinght_move_fns {
            if let Some(possible_board_pos) = shift(&idx) {
                if let Square(Some(searched_piece)) = self[possible_board_pos] {
                    // If moving into squares with ally pieces, stop searching
                    if searched_piece.get_colour() != piece_colour
                        && searched_piece.kind == PieceKind::Knight
                    {
                        attacking_positions.push(possible_board_pos);
                    }
                }
            }
        }
        attacking_positions
    }

    fn move_leave_in_check(&self, mv: Move) -> bool {
        let colour = self.turn.0;
        //eprintln!("move_leave_in_check colour: {colour:?}");
        let mut board = self.clone(); // make move on test board and see if king under attack
        board = board.test_make_legal_move(mv);
        //eprintln!("move_leave_in_check has made test move, king positions of self and test board: {:?} {:?}", self.king_pos, board.king_pos);
        let attacking_squares = board.attacking_squares(board.king_pos.get(colour));
        //eprintln!(
        //    "attacking squares for king after trying move for full test filter{attacking_squares:?}",
        //);
        !attacking_squares.is_empty()
    }

    fn does_pos_block_attack(
        king_pos: BoardPos,
        attacking_pos: BoardPos,
        blocking_pos: BoardPos,
    ) -> bool {
        //eprintln!("Checking if pos blocks:{blocking_pos:?}");
        let attack_direction = BoardDirection::relative_directions(king_pos, attacking_pos)
            .expect("fn assumes that king is being attacked");
        //eprintln!("Attacking directions: {attack_direction:?}");
        if let Some(dir) = BoardDirection::relative_directions(king_pos, blocking_pos) {
            if dir != attack_direction {
                return false;
            }
        } else {
            // blocking piece not in same direction as attcking piece
            //eprintln!("King and blocking_pos aren't in a direction so returning false");
            return false;
        }
        match attack_direction {
            BoardDirection::Vertical => {
                (king_pos.get_row()..=attacking_pos.get_row()).contains(&blocking_pos.get_row())
                    || (attacking_pos.get_row()..=king_pos.get_row())
                        .contains(&blocking_pos.get_row())
            }
            _ => {
                // for horizontal and all diagonal directions (diagonal directions can check row or
                // column because we already assume that we're in the correct diagonal)
                (king_pos.get_column()..=attacking_pos.get_column())
                    .contains(&blocking_pos.get_column())
                    || (attacking_pos.get_column()..=king_pos.get_column())
                        .contains(&blocking_pos.get_column())
            }
        }
    }

    pub fn legal_movable_squares(&self, piece_idx_from: BoardPos) -> Vec<BoardPos> {
        //eprintln!("Finding legal movable squares for piece with index {piece_idx_from:?}");
        // Check if piece to move is possibly pinned
        let piece_to_move = self[piece_idx_from]
            .get_piece()
            .expect("Should be considering legal movable squares of non empty squares only");
        let colour = piece_to_move.colour;
        //eprintln!("Piece to move: {piece_to_move}");
        let full_test_filter = |to: &BoardPos| {
            !self.move_leave_in_check(Move {
                from: piece_idx_from,
                to: *to,
                promotion_type: if to.get_row() == colour.get_promotion_row() {
                    Some(PieceKind::Queen)
                } else {
                    None
                },
            })
        };
        let pseudolegal_moveable_squares = self.pseudolegal_movable_squares(piece_idx_from);
        //eprintln!("pseudolegal_moveable_squares: {pseudolegal_moveable_squares:?}");
        if piece_to_move.kind == PieceKind::King {
            return pseudolegal_moveable_squares
                .into_iter()
                .filter(full_test_filter)
                .collect::<Vec<BoardPos>>();
        }
        // Now we can safely assume piece to move is not king
        if let Some(direction) =
            BoardDirection::relative_directions(piece_idx_from, self.get_current_turn_king_pos())
        {
            if self.is_piece_absolute_pinned(piece_idx_from, direction) {
                // Only moves in pinned direction allowed, i.e cannot move out of absolute pin
                //eprintln!("absolutely pinned");
                return pseudolegal_moveable_squares
                    .into_iter()
                    .filter(|to: &BoardPos| {
                        BoardDirection::relative_directions(piece_idx_from, *to).is_some_and(
                            |move_direction: BoardDirection| move_direction == direction,
                        )
                    })
                    .collect::<Vec<BoardPos>>();
            }
        }
        //eprintln!("legal_movable_squares: Piece to move is not absolutely pinned");
        // Now can assume piece is not absolutely pinned
        if self.in_check {
            //eprintln!("in check");
            // Find attacking squares
            let mut attacking_squares = self.attacking_squares(self.king_pos.get(self.turn.0));
            if attacking_squares.len() == 2 {
                // double attack on king, only king moves are valid, but since piece_to_move is not
                // king, we can just return empty vec
                Vec::new()
            } else if attacking_squares.len() == 1 {
                let attacking_sq = attacking_squares.pop().expect("vec should have 1 element");
                let attacking_piece_kind = self[attacking_sq]
                    .get_piece()
                    .expect("Should be attacked by a non empty piece")
                    .kind;
                match attacking_piece_kind {
                    PieceKind::Knight | PieceKind::Pawn => {
                        pseudolegal_moveable_squares
                            .into_iter()
                            .filter(|to: &BoardPos| *to == attacking_sq)
                            .collect::<Vec<BoardPos>>() // must capture knight
                    }
                    PieceKind::King => Vec::new(), // in situation where testing king move results
                    // in king attacking king
                    kind => {
                        // Attacked by a rook, queen, or bishop, find attacking direction and
                        // filter by moves to a position in between the king and attacking piece in that direction
                        // or pieces that capture the piece
                        //eprintln!("King attacked by {kind:?}");
                        pseudolegal_moveable_squares
                            .into_iter()
                            .filter(|to: &BoardPos| {
                                *to == attacking_sq
                                    || Board::does_pos_block_attack(
                                        self.get_current_turn_king_pos(),
                                        attacking_sq,
                                        *to,
                                    )
                            })
                            .collect::<Vec<BoardPos>>()
                    }
                }
            } else {
                Vec::new()
            }
        } else {
            //eprintln!("Neither pinned nor in check");
            // check not pinned and castle not leave king in check
            if piece_to_move.kind == PieceKind::Pawn {
                //eprintln!("not in check pawn move");
                pseudolegal_moveable_squares
                    .into_iter()
                    .filter(full_test_filter)
                    .collect::<Vec<BoardPos>>()
            } else {
                //eprintln!("legal_movable_squares returning pseudolegal_moveable_squares: {pseudolegal_moveable_squares:?}");
                pseudolegal_moveable_squares
            }
        }
    }

    fn is_piece_absolute_pinned(&self, idx: BoardPos, direction: BoardDirection) -> bool {
        let piece = self[idx]
            .get_piece()
            .expect("Expected piece found empty square");
        fn scan_ray(
            board: &Board,
            start: BoardPos,
            next_fn: impl Fn(&BoardPos) -> Option<BoardPos>,
            our_colour: Colour,
            expected_threats: &[PieceKind],
        ) -> Option<&'static str> {
            let mut pos = start;
            while let Some(new_idx) = next_fn(&pos) {
                ////eprintln!("searched square: {:?}", self[new_idx]);
                match board[new_idx] {
                    Square(Some(Piece { kind, colour })) if colour == our_colour => {
                        if kind == PieceKind::King {
                            return Some("king");
                        } else {
                            return None;
                        }
                    }
                    Square(Some(Piece { kind, colour })) if colour != our_colour => {
                        if expected_threats.contains(&kind) {
                            return Some("threat");
                        } else {
                            return None;
                        }
                    }
                    _ => {}
                };
                pos = new_idx;
            }
            None
        }
        let expected_threats = match direction {
            BoardDirection::Vertical | BoardDirection::Horizontal => {
                &[PieceKind::Rook, PieceKind::Queen]
            }
            BoardDirection::DiagonalNE | BoardDirection::DiagonalNW => {
                &[PieceKind::Bishop, PieceKind::Queen]
            }
        };
        let (forward, backward) = direction.get_move_functions();
        let forward_scan = scan_ray(self, idx, forward, piece.colour, expected_threats);
        let backward_scan = scan_ray(self, idx, backward, piece.colour, expected_threats);
        matches!(
            (forward_scan, backward_scan),
            (Some("king"), Some("threat")) | (Some("threat"), Some("king"))
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standard_board() {
        let board = Board::create_standard();
        assert!(matches!(
            board[BoardPos(0)].0,
            Some(Piece {
                kind: PieceKind::Rook,
                colour: Colour::White
            })
        ));
        assert!(matches!(
            board[BoardPos(63)].0,
            Some(Piece {
                kind: PieceKind::Rook,
                colour: Colour::Black
            })
        ));
        assert!(board[BoardPos(4)].0.unwrap().kind == PieceKind::King);
        assert!(matches!(
            board[BoardPos(1)].0,
            Some(Piece {
                kind: PieceKind::Knight,
                colour: Colour::White,
            }),
        ));
    }

    #[test]
    fn test_chain_moves() {
        let pos = BoardPos::new(11);
        let x =
            BoardPos::chain_try_moves(vec![BoardPos::try_move_up, BoardPos::try_move_right])(&pos);
        assert_eq!(x, Some(BoardPos::new(20)));
    }

    #[test]
    fn test_possible_moves_pawn() {
        let board = Board::create_standard();
        let moves = board.pseudolegal_movable_squares(BoardPos::new(8));
        assert_eq!(moves, vec![BoardPos(24), BoardPos(16)]);
    }

    #[test]
    fn test_possible_moves_king() {
        let board = Board::create_standard();
        let moves = board.pseudolegal_movable_squares(BoardPos::new(4));
        assert_eq!(moves, Vec::new());
    }

    #[test]
    fn test_absolute_pin() {
        let mut board = Board::create_standard();
        board.squares[52] = Square(Some(Piece {
            kind: PieceKind::Rook,
            colour: Colour::Black,
        }));
        assert!(board.is_piece_absolute_pinned(BoardPos::new(12), BoardDirection::Vertical));
    }
    #[test]
    fn test_attacking_squares() {
        let mut board = Board::create_standard();
        board.squares[52] = sq!(Queen, Black);
        board.squares[12] = sq!();
        board.squares[11] = sq!();
        board.squares[32] = sq!(Bishop, Black);
        let attacking = board.attacking_squares(BoardPos(4));
        assert_eq!(attacking, vec![BoardPos(52), BoardPos(32)]);
    }

    #[test]
    fn test_block_attack() {
        let mut board = Board::create_standard();
        board.squares[12] = sq!();
        board.squares[52] = sq!(Queen, Black);
        let does_block = Board::does_pos_block_attack(
            board.get_current_turn_king_pos(),
            BoardPos(52),
            BoardPos(20),
        );
        let does_not_block = Board::does_pos_block_attack(
            board.get_current_turn_king_pos(),
            BoardPos(52),
            BoardPos(21),
        );
        assert!(does_block);
        assert!(!does_not_block);
    }

    #[test]
    fn test_movable_squares_pawn_basic() {
        let board = Board::create_standard();
        let movable_sqs = board.legal_movable_squares(BoardPos(8));
        assert!(movable_sqs.contains(&BoardPos(16)) && movable_sqs.contains(&BoardPos(24)));
    }
    #[test]
    fn test_relative_directions() {
        let idx1 = BoardPos(0);
        let idx2 = BoardPos(24);
        assert_eq!(
            BoardDirection::relative_directions(idx1, idx2),
            Some(BoardDirection::Vertical)
        );
        let idx1 = BoardPos(0);
        let idx2 = BoardPos(1);
        assert_eq!(
            BoardDirection::relative_directions(idx1, idx2),
            Some(BoardDirection::Horizontal)
        );
        let idx1 = BoardPos(1);
        let idx2 = BoardPos(19);
        assert_eq!(
            BoardDirection::relative_directions(idx1, idx2),
            Some(BoardDirection::DiagonalNE)
        );
        let idx1 = BoardPos(10);
        let idx2 = BoardPos(3);
        assert_eq!(
            BoardDirection::relative_directions(idx1, idx2),
            Some(BoardDirection::DiagonalNW)
        );
        let idx1 = BoardPos(0);
        let idx2 = BoardPos(17);
        assert_eq!(BoardDirection::relative_directions(idx1, idx2), None);
    }
    #[test]
    fn test_bit_board_basic() {
        let mut board = Board::create_standard();
        (board, _) = board.clone().make_legal_move(LegalMove::new_unchecked(
            BoardPos(8),
            BoardPos(16),
            None,
        ));
        assert!(!board.piece_bitboards.get(Colour::White, 8));
        assert!(board.piece_bitboards.get(Colour::White, 16));
    }
    #[test]
    fn test_zobrist_hash_starting_board() {
        let board = Board::create_standard();
        assert_eq!(
            board.get_zobrist_hash(),
            board.zobrist.recompute_hash_from_board(&board)
        );
    }
    #[test]
    fn test_zobrist_hash_simple() {
        let mut board = Board::create_standard();
        (board, _) =
            board.make_legal_move(LegalMove::new_unchecked(BoardPos(8), BoardPos(24), None));
        assert_eq!(
            board.get_zobrist_hash(),
            board.zobrist.recompute_hash_from_board(&board)
        );
    }
}
