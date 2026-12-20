use leptos::prelude::*;
use mantine::{TreeController, TreeNode};

#[test]
fn nested_checking_and_range_selection_are_independent() {
    Owner::new().with(|| {
        let nodes = vec![
            TreeNode::new("a", "A").branch(vec![TreeNode::new("b", "B"), TreeNode::new("c", "C")]),
            TreeNode::new("d", "D"),
        ];
        let mut tree = TreeController::new();
        tree.multiple = true;
        tree.initialize(&nodes);
        tree.check("a");
        tree.uncheck("b");
        untrack(|| {
            assert!(tree.is_indeterminate("a"));
            assert!(tree.is_checked("c"));
            tree.select("d");
            tree.select_range("b");
            assert_eq!(
                tree.selected.get(),
                ["b", "c", "d"].map(str::to_owned).into()
            );
            tree.toggle_selected("d");
            assert_eq!(tree.selected.get(), ["b", "c"].map(str::to_owned).into());
            assert!(tree.is_checked("c"));
        });
    });
}
