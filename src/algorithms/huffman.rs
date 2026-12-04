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
        let mut codes:HashMap<char, String> = HashMap::new();

        fn percorrer(no:Option<&HuffmanTreeNode>, caminho: String, codes:&mut HashMap<char, String>){
            if let Some(no_atual) = no {
                if let Some(letra) = no_atual.value{
                    codes.insert(letra, caminho);
                    return;
                }

                percorrer(no_atual.left.as_deref(), caminho.clone() + "0", codes);
                percorrer(no_atual.right.as_deref(), caminho.clone() + "1", codes);
            }
        }
        percorrer(self.root.as_deref(), String::new(), &mut codes);
        codes
    }

    fn encode(&self, text: &str) -> String {
        
        let mut saida = String::new();
        
        for char in text.chars() {
            if let Some(code) = self.codes.get(&char){
                saida.push_str(&code);
            }
        }
        saida
    }

    fn decode(&self, encoded_text: &str) -> String {
        
        let mut saida = String::new();
        let mut atual = &self.root;

        for bit in encoded_text.chars(){
            if bit == '0' {
                if let Some(no) = atual {
                    atual = &no.left;
                }
            }
            else if bit == '1' {
                if let Some(no) = atual {
                    atual = &no.right;
                }
            }

            if let Some(no) = atual {
                if no.left.is_none() && no.right.is_none(){
                    if let Some(letra) = no.value{
                        saida.push(letra);
                    }
                    atual = &self.root;
                }
            }

        }
        
        saida
    }
}

#[test]
fn test_build_code_dict(){
    let tree = HuffmanTree::from_text("aab");
    let expected = HashMap::from([('b', "0".to_string()), ('a', "1".to_string())]);

    assert_eq!(tree.codes, expected)
}

#[test]
fn test_encode_decode(){
    let tree = HuffmanTree::from_text("banana");
    let bits = tree.encode("banana");

    assert_eq!(bits, "001011011");
    assert_eq!(tree.decode(&bits), "banana");
}