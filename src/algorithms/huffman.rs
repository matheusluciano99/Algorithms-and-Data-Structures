use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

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
        let mut counts: HashMap<char, usize> = HashMap::new();
        for char in text.chars(){
            *counts.entry(char).or_insert(0) += 1;
        }

        let mut heap: BinaryHeap<Reverse<HuffmanTreeNode>> = BinaryHeap::new();

        for (char, freq) in counts {
            let leaf = HuffmanTreeNode {
                freq,
                value: Some(char),
                left: None,
                right: None,
            };
            heap.push(Reverse(leaf));
        }

        while heap.len() >= 2 {
            let Reverse(left) = heap.pop().unwrap();
            let Reverse(right) = heap.pop().unwrap();

            let parent = HuffmanTreeNode {
                freq: left.freq + right.freq,
                value: None,
                left: Some(Box::new(left)),
                right: Some(Box::new(right))
            };
            
            heap.push(Reverse(parent));
        }

        let root = heap.pop().map(|Reverse(node)| Box::new(node));
        Self::new(root)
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