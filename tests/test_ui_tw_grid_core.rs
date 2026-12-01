use rust_bricks::ui_tw_grid_core::{
    handle_confirm, handle_digit, handle_down, handle_left, handle_right, handle_up,
    initial_grid_state, sync_col_offset, GridActionKind, GridState,
};

#[test]
fn golden_2d_grid_workflow() {
    let total = 25;
    let mut st = initial_grid_state();

    let r1 = handle_digit(st, total, 2, false);
    assert_eq!(r1.action.kind, GridActionKind::PassThrough);

    let r2 = handle_down(st, total);
    st = r2.state;
    assert_eq!(r2.action.kind, GridActionKind::RedrawOnly);
    assert!(st.select_mode && !st.expanded && st.cursor == 0);

    st = handle_down(st, total).state;
    assert!(st.select_mode && !st.expanded && st.cursor == 1);

    st = handle_right(st, total).state;
    assert!(st.expanded && st.cursor == 1);

    st = handle_right(st, total).state;
    assert_eq!(st.cursor, 10);
    st = handle_right(st, total).state;
    assert_eq!(st.cursor, 19);

    st = handle_left(st, total).state;
    assert!(st.expanded && st.cursor == 10);
    st = handle_left(st, total).state;
    assert!(st.expanded && st.cursor == 1);

    st = handle_left(st, total).state;
    assert!(!st.expanded && st.cursor == 1);

    st = handle_right(st, total).state;
    st = handle_right(st, total).state;
    let r7 = handle_digit(st, total, 3, false);
    assert_eq!(r7.action.kind, GridActionKind::SelectAndCommit);
    assert_eq!(r7.action.commit_index, 11);
    assert!(!r7.state.expanded && !r7.state.select_mode);
}

#[test]
fn boundary_and_redteam_promoted_invariant_shells() {
    let st = initial_grid_state();
    assert_eq!(handle_right(st, 0).action.kind, GridActionKind::PassThrough);
    assert_eq!(handle_right(st, -5).action.kind, GridActionKind::PassThrough);
    assert_eq!(handle_right(st, 181).action.kind, GridActionKind::PassThrough);
    assert_eq!(handle_digit(st, 10, 0, true).action.kind, GridActionKind::PassThrough);
    assert_eq!(handle_digit(st, 10, 10, true).action.kind, GridActionKind::PassThrough);

    // Shrinking candidates clears expanded/select_mode invariants
    let expanded = GridState { expanded: true, select_mode: true, cursor: 4, col_offset: 0 };
    let shrunk_5 = sync_col_offset(expanded, 5);
    assert!(!shrunk_5.expanded && shrunk_5.cursor == 4);
    let shrunk_0 = sync_col_offset(expanded, 0);
    assert!(!shrunk_0.expanded && !shrunk_0.select_mode && shrunk_0.cursor == 0);

    // Single-column typing mode passes through Right
    let r_right = handle_right(st, 5);
    assert_eq!(r_right.action.kind, GridActionKind::PassThrough);
    assert!(!r_right.state.select_mode);

    let up = handle_up(st, 12);
    assert_eq!(up.state.cursor, 11);
    let conf = handle_confirm(up.state, 12);
    assert_eq!(conf.action.kind, GridActionKind::SelectAndCommit);
    assert_eq!(conf.action.commit_index, 11);
}
