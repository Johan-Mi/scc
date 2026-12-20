use std::collections::hash_map::{Entry, HashMap};
use std::hash::Hash;

pub struct Tarjan<Node, NodeUnmanaged> {
    stack: Vec<Node>,
    low: HashMap<NodeUnmanaged, usize>,
}

impl<Node, NodeUnmanaged> Tarjan<Node, NodeUnmanaged> {
    pub fn visit<I>(
        &mut self,
        node: Node,
        successors: &impl Fn(Node) -> I,
        unmanaged: &impl Fn(Node) -> NodeUnmanaged,
        output: &mut impl FnMut(&[Node]),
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
            self.visit(successor, successors, unmanaged, output);
            let other = self.low[&unmanaged(successor)];
            let l = self
                .low
                .get_mut(&unmanaged(node))
                .unwrap_or_else(|| unreachable!());
            *l = (*l).min(other);
        }

        if num == self.low[&unmanaged(node)] {
            let component = &self.stack[stack_pos..];
            output(component);
            self.low
                .extend(component.iter().map(|&it| (unmanaged(it), usize::MAX)));
            self.stack.truncate(stack_pos);
        }
    }
}

impl<Node, NodeUnmanaged> Default for Tarjan<Node, NodeUnmanaged> {
    fn default() -> Self {
        let (stack, low) = (Vec::new(), HashMap::new());
        Self { stack, low }
    }
}
