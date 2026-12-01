use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let inventory = Inventory::try_from(BufReader::new(File::open(path)?))?;

        println!(
            "Product of top 3 IDs: {}",
            inventory.most_common_ids(3).iter().product::<u32>()
        );

        println!(
            "Product of bottom 3 IDs: {}",
            inventory.least_common_ids(3).iter().product::<u32>()
        );

        Ok(())
    } else {
        Err("Usage: day01 INPUT_FILE_PATH".into())
    }
}

struct Inventory {
    crates: HashMap<u32, usize>,
}

impl Inventory {
    pub fn try_from(reader: impl BufRead) -> Result<Self, Box<dyn Error>> {
        let mut crates = HashMap::new();

        for line in reader.lines() {
            let id = line.map(|line| line.parse::<u32>())??;
            *crates.entry(id).or_insert(0) += 1usize;
        }

        Ok(Inventory { crates })
    }

    pub fn most_common_ids(&self, n: usize) -> Vec<u32> {
        let mut pairs: Vec<_> = self.crates.iter().collect();
        pairs.sort_by_key(|pair| pair.1);

        pairs.iter().rev().take(n).map(|pair| *pair.0).collect()
    }

    pub fn least_common_ids(&self, n: usize) -> Vec<u32> {
        let mut pairs: Vec<_> = self.crates.iter().collect();
        pairs.sort_by_key(|pair| pair.1);

        pairs.iter().take(n).map(|pair| *pair.0).collect()
    }
}

#[cfg(test)]
mod test {
    use crate::Inventory;
    use indoc::indoc;
    use std::io::Cursor;

    const TEST_INVENTORY: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn most_common_ids() {
        let inventory = Inventory::try_from(Cursor::new(TEST_INVENTORY.as_bytes())).unwrap();

        assert_eq!(186276u32, inventory.most_common_ids(3).iter().product());
    }

    #[test]
    fn least_common_ids() {
        let inventory = Inventory::try_from(Cursor::new(TEST_INVENTORY.as_bytes())).unwrap();

        assert_eq!(193050u32, inventory.least_common_ids(3).iter().product());
    }
}
