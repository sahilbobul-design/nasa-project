pub struct Block {
    pub index: usize,
    pub data: String,
}

pub struct Blockchain {
    pub chain: Vec<Block>,
}

impl Blockchain {
    pub fn new() -> Self {
        Self {
            chain: vec![Block {
                index: 0,
                data: String::from("Genesis block"),
            }],
        }
    }

    pub fn add_block(&mut self, data: String) {
        let next_index = self.chain.len();
        self.chain.push(Block {
            index: next_index,
            data,
        });
    }

    pub fn print_chain(&self) {
        println!("Blockchain:");
        for block in &self.chain {
            println!("  Block {}: {}", block.index, block.data);
        }
    }
}
