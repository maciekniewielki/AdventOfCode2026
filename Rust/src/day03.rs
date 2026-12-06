use std::{cmp, collections::HashMap, fs, println};

struct Grid {
    data: HashMap<(usize, usize), bool>,
    width: usize,
    height: usize,
}

fn part1(grid: &Grid) -> u64 {
    let mut total_squares = 0u64;
    for size in 1..cmp::max(grid.width, grid.height) {
        total_squares += count_squares_of_size(grid, size, 0);
    }
    return total_squares;
}

fn part2(grid: &Grid) -> u64 {
    let mut total_squares = 0u64;
    for size in 1..cmp::max(grid.width, grid.height) {
        for offset in 0..size {
            total_squares += count_squares_of_size(grid, size, offset);
        }
    }
    return total_squares;
}

fn count_squares_of_size(grid: &Grid, size: usize, offset: usize) -> u64 {
    let end_x = grid.width - size;
    let end_y = grid.height - size;
    let mut squares = 0u64;
    let data = &grid.data;
    for i in 0..end_y {
        for j in 0..end_x {
            let corner1 = &(i + offset, j);
            let corner2 = &(i + size, j + offset);
            let corner3 = &(i, j + size - offset);
            let corner4 = &(i + size - offset, j + size);
            squares += if *data.get(corner1).unwrap_or(&false)
                && *data.get(corner2).unwrap_or(&false)
                && *data.get(corner3).unwrap_or(&false)
                && *data.get(corner4).unwrap_or(&false)
            {
                1
            } else {
                0
            };
        }
    }
    return squares;
}

fn parse(input: &str) -> Grid {
    let mut data: HashMap<(usize, usize), bool> = HashMap::new();
    input.lines().enumerate().for_each(|(j, line)| {
        line.chars().enumerate().for_each(|(i, tree)| {
            data.insert((i, j), tree == '#');
        })
    });
    let width = data.keys().max_by_key(|k| k.0).expect("Width to exist").0 + 1;
    let height = data.keys().max_by_key(|k| k.1).expect("Height to exist").1 + 1;
    return Grid {
        data,
        width,
        height,
    };
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("input.txt file exists");
    let grid = parse(&input);
    let p1 = part1(&grid);
    let p2 = part2(&grid);
    println!("{p1}\n{p2}");
}
