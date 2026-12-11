use petgraph::graph::{NodeIndex, UnGraph};
use std::{
    cmp::max,
    collections::{HashMap, HashSet, VecDeque},
    ops::{Add, Sub},
};

advent_of_code::solution!(6);

const LIGHT_1: (usize, usize) = (47, 30);
const LIGHT_2: (usize, usize) = (29, 59);
const LIGHT_3: (usize, usize) = (56, 35);

struct LightsGraph {
    graph: UnGraph<String, ()>,
    nodes: HashMap<String, NodeIndex>,
}

impl Default for LightsGraph {
    fn default() -> Self {
        Self {
            graph: UnGraph::new_undirected(),
            nodes: HashMap::new(),
        }
    }
}

impl From<&str> for LightsGraph {
    fn from(input: &str) -> Self {
        let mut graph = Self::default();
        let mut edges: HashSet<(&str, &str)> = HashSet::new();

        for line in input.lines() {
            let mut line_parts = line.split("-");
            let source_node_label = line_parts.next().unwrap();
            let target_node_labels = line_parts.next().unwrap().split(",");

            for target_node_label in target_node_labels {
                if !edges.contains(&(target_node_label, source_node_label))
                    && edges.insert((source_node_label, target_node_label))
                {
                    let source_node = graph.get_node_or_insert(source_node_label);
                    let target_node = graph.get_node_or_insert(target_node_label);
                    graph.graph.add_edge(source_node, target_node, ());
                }
            }
        }

        graph
    }
}

impl LightsGraph {
    fn get_node_or_insert(&mut self, label: &str) -> NodeIndex {
        self.nodes
            .entry(label.to_string())
            .or_insert_with(|| self.graph.add_node(label.to_string()))
            .clone()
    }

    fn is_corner(&self, node: NodeIndex) -> bool {
        self.graph.neighbors(node).collect::<Vec<_>>().len() == 2
    }

    fn is_edge(&self, node: NodeIndex) -> bool {
        self.graph.neighbors(node).collect::<Vec<_>>().len() == 3
    }

    fn find_corner(&self) -> NodeIndex {
        self.graph
            .node_indices()
            .find(|node| self.is_corner(*node))
            .unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Coords(usize, usize);

impl From<(usize, usize)> for Coords {
    fn from(value: (usize, usize)) -> Self {
        Coords(value.0, value.1)
    }
}

impl Add<Coords> for Coords {
    type Output = Coords;

    fn add(self, rhs: Coords) -> Coords {
        Coords(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub<Coords> for Coords {
    type Output = Coords;

    fn sub(self, rhs: Coords) -> Self::Output {
        Coords(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Default for Coords {
    fn default() -> Self {
        Coords(0, 0)
    }
}

impl Coords {
    fn x_vector() -> Self {
        Coords(1, 0)
    }

    fn y_vector() -> Self {
        Coords(0, 1)
    }

    fn max(&self, other: &Self) -> Self {
        Coords(max(self.0, other.0), max(self.1, other.1))
    }

    fn swap(&self) -> Self {
        Coords(self.1, self.0)
    }

    fn rotate_90(&self, grid_size: usize) -> Self {
        Coords(self.1, grid_size - self.0 - 1)
    }

    fn rotate_n_times(&self, grid_size: usize, n: usize) -> Self {
        let mut coords = self.clone();
        for _ in 0..n {
            coords = coords.rotate_90(grid_size);
        }

        coords
    }
}

struct LightsGrid {
    graph: LightsGraph,
    coords_by_node: HashMap<NodeIndex, Coords>,
    grid: Vec<Vec<Option<NodeIndex>>>,
    node_queue: VecDeque<NodeIndex>,
}

impl From<LightsGraph> for LightsGrid {
    fn from(graph: LightsGraph) -> Self {
        let node_count = graph.graph.node_count();
        let mut grid = Self {
            graph,
            coords_by_node: HashMap::with_capacity(node_count),
            grid: vec![vec![None; node_count.isqrt()]; node_count.isqrt()],
            node_queue: VecDeque::with_capacity(node_count),
        };

        let corner = grid.graph.find_corner();
        grid.insert_coords(corner, Coords::default());

        let unplaced_neighbor = grid.unplaced_neighbors(corner)[0];
        grid.build_axis(corner, Coords::x_vector());
        grid.build_axis(corner, Coords::y_vector());

        let first_inner_node = grid.unplaced_neighbors(unplaced_neighbor)[0];
        grid.node_queue.push_back(first_inner_node);

        while let Some(node) = grid.node_queue.pop_front() {
            grid.visit_node(node);
        }

        grid
    }
}

impl LightsGrid {
    fn insert_coords(&mut self, node: NodeIndex, coords: Coords) {
        self.coords_by_node.insert(node, coords);
        self.grid[coords.0][coords.1] = Some(node);
    }

    fn neighbors(&self, node: NodeIndex) -> impl Iterator<Item = NodeIndex> {
        self.graph.graph.neighbors(node).into_iter()
    }

    fn placed_neighbors(&self, node: NodeIndex) -> Vec<(&NodeIndex, &Coords)> {
        self.neighbors(node)
            .filter_map(|n| self.coords_by_node.get_key_value(&n))
            .collect()
    }

    fn unplaced_neighbors(&self, node: NodeIndex) -> Vec<NodeIndex> {
        self.neighbors(node)
            .filter(|n| !self.coords_by_node.contains_key(n))
            .collect()
    }

    fn build_axis(&mut self, start_corner: NodeIndex, vector: Coords) {
        let mut prev_node = None;
        let mut next_coords = vector;
        let mut next_node = Some(self.unplaced_neighbors(start_corner)[0]);

        while let Some(node) = next_node {
            self.insert_coords(node, next_coords);

            prev_node = next_node;
            next_coords = next_coords + vector;
            next_node = self
                .unplaced_neighbors(node)
                .into_iter()
                .find(|n| self.graph.is_edge(*n));
        }

        let end_corner = self
            .unplaced_neighbors(prev_node.unwrap())
            .into_iter()
            .find(|n| self.graph.is_corner(*n));

        self.insert_coords(end_corner.unwrap(), next_coords);
    }

    fn visit_node(&mut self, node: NodeIndex) {
        if self.coords_by_node.contains_key(&node) {
            return;
        }

        self.insert_coords(node, self.calc_coords(node));

        for neighbor in self.unplaced_neighbors(node) {
            self.node_queue.push_back(neighbor);
        }
    }

    fn calc_coords(&self, node: NodeIndex) -> Coords {
        let placed_neighbors = self.placed_neighbors(node);

        placed_neighbors[0].1.max(placed_neighbors[1].1)
    }

    fn size(&self) -> usize {
        self.graph.graph.node_count().isqrt()
    }

    fn coords_by_node_label(&self, node_label: &str) -> Option<Coords> {
        self.graph
            .nodes
            .get(node_label)
            .map(|index| self.coords_by_node.get(index).unwrap().clone())
    }

    fn verify_light_coords(
        &self,
        light_label: &str,
        expected: Coords,
        rotations: usize,
        mirrored: bool,
        offset: Coords,
    ) -> bool {
        let mut light_node_coords = self.coords_by_node_label(light_label).unwrap();
        light_node_coords = light_node_coords.rotate_n_times(self.size(), rotations);

        if mirrored {
            light_node_coords = light_node_coords.swap();
        }

        light_node_coords = light_node_coords + offset;
        light_node_coords == expected
    }

    fn verify_orientation(&self, rotations: usize, mirrored: bool, offset: Coords) -> bool {
        self.verify_light_coords("1", LIGHT_1.into(), rotations, mirrored, offset)
            && self.verify_light_coords("2", LIGHT_2.into(), rotations, mirrored, offset)
            && self.verify_light_coords("3", LIGHT_3.into(), rotations, mirrored, offset)
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let graph = LightsGraph::from(input);
    let grid = LightsGrid::from(graph);
    let grid_size = grid.size();

    let middle_node = grid.grid[grid_size / 2][grid_size / 2].unwrap();
    grid.graph.graph.node_weight(middle_node).cloned()
}

pub fn part_two(input: &str) -> Option<String> {
    let graph = LightsGraph::from(input);
    let grid = LightsGrid::from(graph);
    let grid_size = grid.size();

    let light_1_exptected = Coords::from(LIGHT_1);
    let mut light_1_actual = grid.coords_by_node_label("1").unwrap();
    let mut rotations = 0;
    let mut mirrored = false;
    let mut offset = Coords::default();

    // Try all 4 rotations and their mirrored variants
    for i in 0..4 {
        rotations = i;
        mirrored = false;
        if light_1_exptected.0 >= light_1_actual.0 && light_1_exptected.1 >= light_1_actual.1 {
            offset = light_1_exptected - light_1_actual;
            if grid.verify_orientation(i, mirrored, offset) {
                break;
            }
        }

        mirrored = true;
        if light_1_exptected.0 >= light_1_actual.swap().0
            && light_1_exptected.1 >= light_1_actual.swap().1
        {
            offset = Coords::from(LIGHT_1) - light_1_actual.swap();
            if grid.verify_orientation(i, mirrored, offset) {
                break;
            }
        }

        light_1_actual = light_1_actual.rotate_90(grid_size);
    }

    let mut light_2026 = grid.coords_by_node_label("2026").unwrap();
    light_2026 = light_2026.rotate_n_times(grid_size, rotations);

    if mirrored {
        light_2026 = light_2026.swap();
    }

    light_2026 = light_2026 + offset;

    Some(format!("{},{}", light_2026.0, light_2026.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_one(&input);
        assert_eq!(result, Some("6".to_string()));
    }
}
