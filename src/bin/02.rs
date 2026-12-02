use advent_of_code::parse_chars;
use std::collections::HashMap;

advent_of_code::solution!(2);

const WAYPOINTS: [&str; 6] = ["r", "o", "y", "g", "b", "v"];

fn get_waypoint_indices<'a>() -> HashMap<&'a str, usize> {
    let mut waypoint_indices = HashMap::with_capacity(WAYPOINTS.len());
    WAYPOINTS.iter().enumerate().for_each(|(i, a)| {
        waypoint_indices.insert(*a, i);
    });

    waypoint_indices
}

fn calculate_waypoint_distance(
    waypoint_indices: &HashMap<&str, usize>,
    start: &str,
    end: &str,
) -> usize {
    let waypoints_count = waypoint_indices.len();

    if start == end {
        return waypoints_count;
    }

    (waypoints_count + waypoint_indices[end] - waypoint_indices[start]) % waypoints_count
}

fn get_furthest_waypoint_with_distance<'a>(
    waypoint_indices: &HashMap<&str, usize>,
    waypoint_available_counts: &HashMap<&'a str, usize>,
    start: &str,
) -> Option<(&'a str, usize)> {
    let available_waypoints_with_distances =
        waypoint_available_counts
            .iter()
            .filter_map(|(wp, count)| match count {
                0 => None,
                _ => Some((
                    *wp,
                    calculate_waypoint_distance(waypoint_indices, start, wp),
                )),
            });

    available_waypoints_with_distances.max_by_key(|(_, dist)| *dist)
}

pub fn part_one(input: &str) -> Option<usize> {
    let waypoint_indices = get_waypoint_indices();

    let total_distance = parse_chars(input)
        .iter()
        .fold((WAYPOINTS[0], 0), |(current_wp, total_dist), next_wp| {
            (
                next_wp,
                total_dist + calculate_waypoint_distance(&waypoint_indices, current_wp, next_wp),
            )
        })
        .1;

    Some(total_distance)
}

pub fn part_two(input: &str) -> Option<usize> {
    let waypoint_indices = get_waypoint_indices();
    let input_waypoints = parse_chars(input);
    let mut waypoint_available_counts = HashMap::with_capacity(WAYPOINTS.len());

    for wp in input_waypoints.iter() {
        *waypoint_available_counts.entry(*wp).or_insert(0) += 1;
    }

    let mut total_distance = 0;
    let mut last_wp = WAYPOINTS[0];

    for _ in 0..input_waypoints.len() {
        let (wp, dist) = get_furthest_waypoint_with_distance(
            &waypoint_indices,
            &waypoint_available_counts,
            last_wp,
        )
        .unwrap();

        total_distance += dist;
        last_wp = wp;

        waypoint_available_counts
            .entry(last_wp)
            .and_modify(|v| *v -= 1);
    }

    Some(total_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(25));
    }
}
