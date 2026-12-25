use check_buddy::{piece_color::PieceColor, position_move::PositionMove, BoardMap, BoardOutcome};

#[test]
fn fools_mate_ends_the_game_on_blacks_move() {
    let mut board = BoardMap::starting();
    for (from, to) in [
        ([6, 5], [5, 5]), // f3
        ([1, 4], [3, 4]), // e5
        ([6, 6], [4, 6]), // g4
        ([0, 3], [4, 7]), // Qh4#
    ] {
        assert_eq!(board.outcome(), None);
        board.single_move_turn(PositionMove::new(from, to)).unwrap();
    }

    assert_eq!(
        board.outcome(),
        Some(BoardOutcome::Checkmate {
            winner: PieceColor::Black
        })
    );
}

#[test]
fn trapped_king_is_only_mated_when_attacked() {
    let mate = BoardMap::from_fen("7k/5KQ1/8/8/8/8/8/8 b - - 0 1");
    assert_eq!(
        mate.outcome(),
        Some(BoardOutcome::Checkmate {
            winner: PieceColor::White
        })
    );

    let stalemate = BoardMap::from_fen("7k/5K2/6Q1/8/8/8/8/8 b - - 0 1");
    assert_eq!(stalemate.outcome(), Some(BoardOutcome::Stalemate));
}

#[test]
fn a_piece_can_block_check_even_if_the_king_cannot_move() {
    // Black can interpose the knight on h7.
    let board = BoardMap::from_fen("5n1k/5K2/8/8/8/8/8/7R b - - 0 1");
    assert!(board.gen_legal_positions([0, 7]).is_empty());
    assert_eq!(board.outcome(), None);
}

#[test]
fn an_empty_board_is_not_a_stalemate() {
    assert_eq!(BoardMap::empty().outcome(), None);
}
