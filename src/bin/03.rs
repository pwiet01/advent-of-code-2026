use std::collections::HashSet;

advent_of_code::solution!(3);

// (X, Y)
type Coords = (usize, usize);

struct TreeMap {
    trees: HashSet<Coords>,
    pairs: Vec<TreePair>,
}

impl From<&str> for TreeMap {
    fn from(s: &str) -> Self {
        let mut tree_map = Self {
            trees: HashSet::new(),
            pairs: Vec::new(),
        };

        for (y, line) in s.lines().enumerate() {
            for (x, _) in line.chars().enumerate().filter(|&(_, c)| c == '#') {
                tree_map.insert_tree((x, y));
            }
        }

        tree_map
    }
}

impl TreeMap {
    fn insert_tree(&mut self, tree: Coords) {
        for first_tree in &self.trees {
            self.pairs.push(TreePair {
                first_tree: *first_tree,
                second_tree: tree,
            })
        }

        self.trees.insert(tree);
    }

    fn is_tree(&self, coords: Coords) -> bool {
        self.trees.contains(&coords)
    }

    fn count_squares(&self, include_pairs_with_different_y: bool) -> u64 {
        self.pairs
            .iter()
            .filter(|pair| {
                include_pairs_with_different_y || pair.first_tree.1 == pair.second_tree.1
            })
            .fold(
                0,
                |sum, pair| {
                    if pair.has_square(self) { sum + 1 } else { sum }
                },
            )
    }
}

struct TreePair {
    first_tree: Coords,
    second_tree: Coords,
}

impl TreePair {
    // Returns the (earlier) pair, that would build a square with this pair
    fn get_complementary_pair(&self) -> Option<Self> {
        if self.second_tree.0 <= self.first_tree.0 {
            return None;
        }

        let x_offset = self.second_tree.0 - self.first_tree.0;
        let y_offset = self.second_tree.1 - self.first_tree.1;

        let first_target_x = self.first_tree.0 + y_offset;
        let first_target_y = self.first_tree.1.checked_sub(x_offset);

        first_target_y.map(|first_target_y| {
            let second_target_x = first_target_x + x_offset;
            let second_target_y = first_target_y + y_offset;

            Self {
                first_tree: (first_target_x, first_target_y),
                second_tree: (second_target_x, second_target_y),
            }
        })
    }

    // Check if there is a pair in a previous line that can build a square with this pair
    fn has_square(&self, tree_map: &TreeMap) -> bool {
        self.get_complementary_pair().is_some_and(|pair| {
            tree_map.is_tree(pair.first_tree) && tree_map.is_tree(pair.second_tree)
        })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let tree_map: TreeMap = input.into();
    Some(tree_map.count_squares(false))
}

pub fn part_two(input: &str) -> Option<u64> {
    let tree_map: TreeMap = input.into();
    Some(tree_map.count_squares(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(5));
    }
}
