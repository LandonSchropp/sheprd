use super::*;
use crate::config::WorkspaceGroups;
use crate::sidebar::workspaces::visible_workspace_rows;
use std::collections::HashSet;

#[test]
fn every_workspace_is_a_top_level_row_in_order() {
    let mut workspaces = crate::session_model::of_snapshot(&layout_tests::snapshot(4)).workspaces;
    for (workspace, (cwd, linked)) in workspaces.iter_mut().zip([
        ("/hub/repo", false),
        ("/trees/a", true),
        ("/hub/repo", false),
        ("/trees/a", true),
    ]) {
        workspace.cwd = cwd.into();
        workspace.worktree = Some(sheprd_session::Worktree {
            key: "/hub/repo/.git".into(),
            label: "repo".into(),
            linked,
        });
    }
    let flat = WorkspaceGroups {
        flat: true,
        ..WorkspaceGroups::default()
    };
    let folded = HashSet::from(["/hub/repo/.git".to_owned()]);
    assert_eq!(
        visible_workspace_rows(&workspaces, &folded, &flat),
        (0..4).map(|index| (index, 0, None)).collect::<Vec<_>>()
    );
}
