use std::collections::HashMap;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct HuffmanTreeNode {
    freq: usize,
    value: Option<char>,
    left: Option<Box<HuffmanTreeNode>>,
    right: Option<Box<HuffmanTreeNode>>,
}

struct HuffmanTree {
    root: Option<Box<HuffmanTreeNode>>,
    codes: HashMap<char, String>,
}

impl HuffmanTree {
    fn new(root: Option<Box<HuffmanTreeNode>>) -> Self {
        let mut tree = Self {
            root,
            codes: HashMap::new(),
        };

        tree.codes = tree.build_code_dict();
        tree
    }

    fn from_text(text: &str) -> Self {
        todo!()
    }

    fn build_code_dict(&self) -> HashMap<char, String> {
        todo!()
    }

    fn encode(&self, text: &str) -> String {
        todo!()
    }

    fn decode(&self, encoded_text: &str) -> String {
        todo!()
    }
}