// impl WireScan: the integer-zero rewrite and the scan's path reads, over its private arena.

use serde_json::Value;

use super::{push_members, WireScan};
#[cfg(test)]
use super::Member;

impl WireScan {
    #[cfg(test)]
    pub(crate) fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Write integer 0 over each recorded `-0` in `root`, the value serde_json
    /// built from the scanned text, where it holds the Double -0.0 that
    /// serde_json visits an integer-written `-0` as. The arena and the value
    /// are walked together from the root, each container once: its entries
    /// are matched against the arena nodes under it in one pass, so a long
    /// key is hashed once, never once per `-0` under it, and the work is
    /// linear in the text. Returns how many arena nodes it resolved, which
    /// the linearity gate reads.
    pub(crate) fn rewrite_negative_zeros(&self, root: &mut Value) -> usize {
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        let mut roots: Vec<usize> = Vec::new();
        for (node, (parent, _)) in self.nodes.iter().enumerate() {
            match parent {
                Some(p) => children[*p].push(node),
                None => roots.push(node),
            }
        }
        let mut leaf = vec![false; self.nodes.len()];
        for &node in &self.integer_negative_zeros {
            leaf[node] = true;
        }
        // An explicit stack, not recursion: a node chain is as deep as the
        // text's nesting.
        let mut stack: Vec<(&mut Value, usize)> = Vec::new();
        let mut resolved = push_members(root, &roots, &self.nodes, &mut stack);
        while let Some((value, node)) = stack.pop() {
            if leaf[node] {
                if value.is_f64() && value.as_f64() == Some(0.0) {
                    *value = Value::Number(0.into());
                }
                continue;
            }
            resolved += push_members(value, &children[node], &self.nodes, &mut stack);
        }
        resolved
    }

    /// Call `f` with the path, root first, of each recorded `-0`. One buffer
    /// is reused across paths.
    #[cfg(test)]
    pub(crate) fn for_each_negative_zero_path(&self, mut f: impl FnMut(&[&Member])) {
        let mut path: Vec<&Member> = Vec::new();
        for &leaf in &self.integer_negative_zeros {
            path.clear();
            let mut at = Some(leaf);
            while let Some(node) = at {
                path.push(&self.nodes[node].1);
                at = self.nodes[node].0;
            }
            path.reverse();
            f(&path);
        }
    }
}
