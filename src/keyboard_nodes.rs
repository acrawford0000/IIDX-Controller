//! Linux exposes separate event nodes for typing keys, media keys and other interfaces.
use std::collections::BTreeSet;

#[derive(Debug)]
pub struct Node {
    pub name: String,
    pub physical: String,
    pub number: u32,
    pub keys: [u64; 4],
}

impl Node {
    pub fn new(name: String, physical: String, number: u32, capabilities: &str) -> Option<Self> {
        let mut keys = [0; 4];
        // Linux x86_64 prints high words first, omitting leading zero words.
        for (word, hex) in keys.iter_mut().zip(capabilities.split_whitespace().rev()) {
            *word = u64::from_str_radix(hex, 16).ok()?;
        }
        // Exclude devices exposing only pointer buttons or power/sleep.
        if name.is_empty() || keys[0] & !3 == 0 && keys[1] & ((1 << 48) - 1) == 0 {
            return None;
        }
        Some(Self {
            name,
            physical,
            number,
            keys,
        })
    }
    fn has(&self, code: u16) -> bool {
        let code = usize::from(code);
        code < 256 && self.keys[code / 64] & (1u64 << (code % 64)) != 0
    }
    pub fn matches(&self, bindings: &[u16]) -> usize {
        bindings.iter().filter(|&&k| self.has(k)).count()
    }
    pub fn typing(&self) -> bool {
        self.matches(&[16, 17, 18, 30, 31, 32, 33, 36, 37, 38, 44, 45, 46, 57]) >= 6
    }
    pub fn path(&self) -> String {
        format!("/dev/input/event{}", self.number)
    }
}

pub fn candidates(mut nodes: Vec<Node>) -> Vec<(String, Node)> {
    // Choose the full keyboard for legacy ambiguous IDs, even when a media node
    // sorts first. Never silently open a different node after permission denial.
    nodes.sort_by_key(|n| {
        (
            !n.typing(),
            std::cmp::Reverse(n.keys[0].count_ones()),
            n.number,
        )
    });
    let mut seen = BTreeSet::new();
    nodes
        .into_iter()
        .map(|node| {
            let mut id = format!("key:{}:{}", node.name, node.physical);
            if !seen.insert(id.clone()) {
                id.push_str(&format!(":event{}", node.number));
            }
            (id, node)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_interfaces_choose_typing_node_and_are_individually_selectable() {
        let media = Node::new("USB".into(), "".into(), 2, "4000000000000 4000000000 0").unwrap();
        let keyboard = Node::new(
            "USB".into(),
            "".into(),
            12,
            "402000002 3803078f800d001 feffffdfffefffff fffffffffffffffe",
        )
        .unwrap();
        let nodes = candidates(vec![media, keyboard]);
        assert_eq!(nodes[0].0, "key:USB:");
        assert_eq!(nodes[0].1.number, 12);
        assert_eq!(nodes[0].1.path(), "/dev/input/event12");
        assert_ne!(nodes[0].0, nodes[1].0);
        assert_eq!(nodes[0].1.matches(&[32, 33, 36, 37, u16::MAX]), 4);
        assert_eq!(nodes[1].1.matches(&[32, 33, 36, 37]), 0);
    }
    #[test]
    fn ignore_pointer_buttons_and_power_devices() {
        for mask in ["10000 0 0 0 0", "10000000000000 0", ""] {
            assert!(Node::new("Other".into(), "".into(), 0, mask).is_none());
        }
    }
}
