//Marjanski Mihajlo E2 89 2024

use itertools::Itertools;
use std::collections::HashMap;
use std::time::Instant;
use rayon::prelude::*;

fn main(){
	let start = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let city_num = &args[1].parse::<i32>().unwrap(); 

    let data = include_str!("../input.txt");

    let mut city_index = HashMap::new();
    let mut index = 0;
    
    for line in data.lines() {
        let parts: Vec<&str> = line.split(',').collect();
        let city1 = format!("{}", parts[0]);
        let city2 = format!("{}", parts[2]);

        if !city_index.contains_key(&city1) {
            city_index.insert(city1, index);
            index += 1;
        }
        if !city_index.contains_key(&city2) {
            city_index.insert(city2, index);
            index += 1;
        }
    }
    
    let size = city_index.len();
    let mut distance_matrix = vec![vec![0; size]; size];

    for line in data.lines() {
        let parts: Vec<&str> = line.split(',').collect();
        let city1 = format!("{}", parts[0]);
        let city2 = format!("{}", parts[2]);
        let dist: i32 = parts[4].parse().unwrap();

        let i = city_index[&city1];
        let j = city_index[&city2];

        distance_matrix[i][j] = dist;
        distance_matrix[j][i] = dist;
    }
    let cities: Vec<i32> = (1..*city_num).collect();
    let mut permutations: Vec<Vec<&i32>> = cities.iter().permutations(cities.len()).collect();
    for perm in &mut permutations{
        perm.insert(0,&0);
        perm.push(&0);
    }

    let (min_dist, route) = permutations
    .par_iter()
    .map(|perm| {
        let distance = calculate_distance(perm, &distance_matrix);
        (distance, perm)
    })
    .min_by_key(|&(distance, _)| distance)
    .unwrap();

    println!("{:?}",min_dist);
    println!("{:?}",route);
    let duration = start.elapsed();
    println!("{:?}",duration);
}


fn calculate_distance(permutation: &Vec<&i32>, distance_matrix: &Vec<Vec<i32>>) -> i32 {
    let mut total = 0;
    for i in 0..permutation.len()-1 {
        let x: usize = *permutation[i] as usize;
        let y: usize = *permutation[i+1] as usize;
        total += distance_matrix[x][y];
    }

    total
}
