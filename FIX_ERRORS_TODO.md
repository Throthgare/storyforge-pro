# Fix Compilation Errors - TODO

## Issue 1: Duplicate definition of `show_timeline_view` in main.rs
- **File**: src/main.rs
- **Line**: ~821 and ~1038
- **Fix**: Remove the first definition of `show_timeline_view` (around line 821)
- **Status**: PENDING

## Issue 2: Type mismatch for word_count sum
- **Files**: src/main.rs (lines 344, 932)
- **Fix**: Convert u32 to usize when summing: `.map(|c| c.word_count as usize).sum()`
- **Status**: PENDING

## Issue 3: Missing NodeStatus variants
- **File**: src/main.rs (lines 850-852)
- **Fix**: Change `Outline`, `Writing`, `Review` to `Draft`, `InProgress`, `Complete`
- **Status**: PENDING

## Issue 4: Missing NodePriority::Critical
- **File**: src/main.rs (line 970)
- **Fix**: Remove `Critical` or replace with `High`
- **Status**: PENDING

## Issue 5: Missing Color32::ORANGE
- **File**: src/main.rs (line 852)
- **Fix**: Use `Color32::from_rgb(255, 165, 0)` instead
- **Status**: PENDING

## Issue 6: Missing field `label` on Connection
- **File**: src/main.rs (lines 1337, 1342)
- **Fix**: Either add label field to Connection struct or remove references
- **Status**: PENDING

## Issue 7: Non-exhaustive patterns in status_bar.rs
- **File**: src/status_bar.rs (line 148)
- **Fix**: Add `ViewState::Timeline` and `ViewState::Statistics` cases
- **Status**: PENDING

## Issue 8: Non-exhaustive patterns in toolbar.rs
- **File**: src/toolbar.rs (line 76)
- **Fix**: Add `ViewState::Timeline` and `ViewState::Statistics` cases
- **Status**: PENDING

## Issue 9: word_count collect issue
- **File**: src/main.rs (line 979)
- **Fix**: Convert u32 to usize: `c.word_count as usize`
- **Status**: PENDING

## After fixes:
- Run `cargo check` to verify all errors are fixed
- Run `cargo build` to confirm successful compilation

