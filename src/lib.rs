use std::collections::hash_map::{Entry, HashMap};
use std::hash::Hash;

pub struct Tarjan<Node, NodeUnmanaged> {
    result: jagged::Vec<Node>,
    stack: Vec<Node>,
    low: HashMap<NodeUnmanaged, usize>,
}

impl<Node, NodeUnmanaged> Tarjan<Node, NodeUnmanaged> {
    pub fn visit<I>(
        &mut self,
        node: Node,
        successors: &impl Fn(Node) -> I,
        unmanaged: &impl Fn(Node) -> NodeUnmanaged,
    ) where
        Node: Copy,
        NodeUnmanaged: Eq + Hash,
        I: Iterator<Item = Node>,
    {
        let num = self.low.len();
        match self.low.entry(unmanaged(node)) {
            Entry::Occupied(_) => return,
            Entry::Vacant(it) => _ = it.insert(num),
        }
        let stack_pos = self.stack.len();
        self.stack.push(node);

        for successor in successors(node) {
            self.visit(successor, successors, unmanaged);
            let other = self.low[&unmanaged(successor)];
            let l = self
                .low
                .get_mut(&unmanaged(node))
                .unwrap_or_else(|| unreachable!());
            *l = (*l).min(other);
        }

        if num == self.low[&unmanaged(node)] {
            let done = self.stack[stack_pos..]
                .iter()
                .map(|&it| (unmanaged(it), usize::MAX));
            self.low.extend(done);
            self.result.extend(self.stack.drain(stack_pos..));
            self.result.delimit();
        }
    }

    #[must_use]
    pub fn finish(self) -> jagged::Vec<Node> {
        self.result
    }
}

impl<Node, NodeUnmanaged> Default for Tarjan<Node, NodeUnmanaged> {
    fn default() -> Self {
        let (result, stack, low) = (jagged::Vec::default(), Vec::new(), HashMap::new());
        Self { result, stack, low }
    }
}
