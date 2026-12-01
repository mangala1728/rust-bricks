// ## Map
// Role: core/ui_tw_grid_core — 純 09 合約 2D 候選字網格狀態機（9 列 × 最多 5 欄展開/收合與 FFI 傳值介面，無外部依賴）。
// Inputs: GridState、候選數 total [0..180]、按鍵事件（Up/Down/Left/Right/Digit 1..9/Confirm）。
// Outputs: 新 GridState 與 GridAction（PassThrough | RedrawOnly | SelectAndCommit(index)）。
// Invariants: 零全域可變狀態、零遞迴、零 unsafe 或 unwrap、數值參數全具 @domain 邊界守衛、expanded==true 僅於 total > 9 成立。



/// Number of candidate rows displayed per vertical column.
pub const ROWS_PER_COL: i32 = 9;
/// Maximum number of visible columns rendered simultaneously in expanded 2D mode.
pub const MAX_VIS_COLS: i32 = 5;
/// Upper bound of candidates fetched into a single 2D grid window.
pub const MAX_CANDIDATES: i32 = 180;

/// Action emitted by the 2D grid state machine after handling a key event.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridActionKind {
    PassThrough = 0,
    RedrawOnly = 1,
    SelectAndCommit = 2,
}

/// Resulting UI action and optional candidate index to select.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridAction {
    pub kind: GridActionKind,
    pub commit_index: i32,
}

/// Immutable-by-value state of the 2D candidate popup for one input context.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridState {
    pub expanded: bool,
    pub select_mode: bool,
    pub cursor: i32,
    pub col_offset: i32,
}

/// Combined state transition output passed by value across FFI without pointers.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridStepResult {
    pub state: GridState,
    pub action: GridAction,
}

/// Return a clean initial `GridState`.
///
/// @outputs: 1
pub fn initial_grid_state() -> GridState {
    GridState {
        expanded: false,
        select_mode: false,
        cursor: 0,
        col_offset: 0,
    }
}

/// Clamp `cursor` and `col_offset` to keep the active column visible.
///
/// @outputs: 3
/// @domain: total [0..180]
pub fn sync_col_offset(st: GridState, total: i32) -> GridState {
    if !(0..=MAX_CANDIDATES).contains(&total) || total == 0 {
        return initial_grid_state();
    }
    let cursor = st.cursor.clamp(0, total - 1);
    let cur_col = cursor / ROWS_PER_COL;
    let total_cols = (total + ROWS_PER_COL - 1) / ROWS_PER_COL;
    if !st.expanded || total <= ROWS_PER_COL {
        return GridState { expanded: false, cursor, col_offset: cur_col, ..st };
    }
    let mut offset = st.col_offset;
    if cur_col < offset {
        offset = cur_col;
    } else if cur_col >= offset + MAX_VIS_COLS {
        offset = cur_col - MAX_VIS_COLS + 1;
    }
    let max_off = (total_cols - MAX_VIS_COLS).max(0);
    GridState {
        cursor,
        col_offset: offset.clamp(0, max_off),
        ..st
    }
}

/// Handle `Right` arrow key: expand 2D grid or advance one column right.
///
/// @outputs: 4
/// @domain: total [0..180]
pub fn handle_right(st: GridState, total: i32) -> GridStepResult {
    if !(1..=MAX_CANDIDATES).contains(&total) {
        return pass_through(st);
    }
    let mut next = sync_col_offset(st, total);
    if !next.select_mode && total <= ROWS_PER_COL {
        return pass_through(next);
    }
    next.select_mode = true;
    if !next.expanded {
        if total > ROWS_PER_COL {
            next.expanded = true;
            next = sync_col_offset(next, total);
        }
        return redraw_only(next);
    }
    let col = next.cursor / ROWS_PER_COL;
    let row = next.cursor % ROWS_PER_COL;
    let total_cols = (total + ROWS_PER_COL - 1) / ROWS_PER_COL;
    if col + 1 < total_cols {
        next.cursor = ((col + 1) * ROWS_PER_COL + row).min(total - 1);
        next = sync_col_offset(next, total);
    }
    redraw_only(next)
}

/// Handle `Left` arrow key: step one column left or collapse back to 1 column at col 0.
///
/// @outputs: 4
/// @domain: total [0..180]
pub fn handle_left(st: GridState, total: i32) -> GridStepResult {
    if !(1..=MAX_CANDIDATES).contains(&total) {
        return pass_through(st);
    }
    let mut next = sync_col_offset(st, total);
    let col = next.cursor / ROWS_PER_COL;
    let row = next.cursor % ROWS_PER_COL;
    if next.expanded {
        return handle_left_expanded(next, col, row, total);
    }
    if next.select_mode && col > 0 {
        next.cursor = (col - 1) * ROWS_PER_COL + row;
        return redraw_only(sync_col_offset(next, total));
    }
    next.select_mode = false;
    pass_through(next)
}

/// @outputs: 3
/// @domain: col [0..20]
/// @domain: row [0..8]
/// @domain: total [1..180]
fn handle_left_expanded(st: GridState, col: i32, row: i32, total: i32) -> GridStepResult {
    if !(0..=20).contains(&col) || !(0..ROWS_PER_COL).contains(&row) || !(1..=MAX_CANDIDATES).contains(&total) {
        return pass_through(st);
    }
    let mut next = st;
    if col > 0 {
        next.cursor = (col - 1) * ROWS_PER_COL + row;
        return redraw_only(sync_col_offset(next, total));
    }
    next.expanded = false;
    next.col_offset = 0;
    redraw_only(next)
}

/// Handle `Down` arrow key: open menu on index 0 first, then advance row by row.
///
/// @outputs: 3
/// @domain: total [0..180]
pub fn handle_down(st: GridState, total: i32) -> GridStepResult {
    if !(1..=MAX_CANDIDATES).contains(&total) {
        return pass_through(st);
    }
    let mut next = sync_col_offset(st, total);
    if !next.select_mode {
        next.select_mode = true;
        next.cursor = 0;
        return redraw_only(sync_col_offset(next, total));
    }
    next.cursor = if next.cursor + 1 < total { next.cursor + 1 } else { 0 };
    redraw_only(sync_col_offset(next, total))
}

/// Handle `Up` arrow key: enter select mode and move highlight upward.
///
/// @outputs: 2
/// @domain: total [0..180]
pub fn handle_up(st: GridState, total: i32) -> GridStepResult {
    if !(1..=MAX_CANDIDATES).contains(&total) {
        return pass_through(st);
    }
    let mut next = sync_col_offset(st, total);
    next.select_mode = true;
    next.cursor = if next.cursor > 0 { next.cursor - 1 } else { total - 1 };
    redraw_only(sync_col_offset(next, total))
}

/// Handle digit keys `1..9`: pass through during typing, select row in active column when selecting.
///
/// @outputs: 4
/// @domain: total [0..180]
/// @domain: digit_1_to_9 [1..9]
pub fn handle_digit(
    st: GridState,
    total: i32,
    digit_1_to_9: i32,
    force_select: bool,
) -> GridStepResult {
    if !(1..=MAX_CANDIDATES).contains(&total) || !(1..=9).contains(&digit_1_to_9) {
        return pass_through(st);
    }
    if !st.select_mode && !st.expanded && !force_select {
        return pass_through(st);
    }
    let clamped = sync_col_offset(st, total);
    let col = clamped.cursor / ROWS_PER_COL;
    let target = col * ROWS_PER_COL + (digit_1_to_9 - 1);
    let cleared = initial_grid_state();
    if target < total {
        return GridStepResult {
            state: cleared,
            action: GridAction { kind: GridActionKind::SelectAndCommit, commit_index: target },
        };
    }
    redraw_only(cleared)
}

/// Handle `Enter`/`Space` confirmation while in select or expanded mode.
///
/// @outputs: 3
/// @domain: total [0..180]
pub fn handle_confirm(st: GridState, total: i32) -> GridStepResult {
    if !(1..=MAX_CANDIDATES).contains(&total) {
        return pass_through(st);
    }
    if !st.select_mode && !st.expanded {
        return pass_through(st);
    }
    let idx = st.cursor.clamp(0, total - 1);
    GridStepResult {
        state: initial_grid_state(),
        action: GridAction { kind: GridActionKind::SelectAndCommit, commit_index: idx },
    }
}

/// @outputs: 1
pub(crate) fn pass_through(st: GridState) -> GridStepResult {
    GridStepResult {
        state: st,
        action: GridAction { kind: GridActionKind::PassThrough, commit_index: -1 },
    }
}

/// @outputs: 1
pub(crate) fn redraw_only(st: GridState) -> GridStepResult {
    GridStepResult {
        state: st,
        action: GridAction { kind: GridActionKind::RedrawOnly, commit_index: -1 },
    }
}
