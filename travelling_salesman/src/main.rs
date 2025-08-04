//Marjanski Mihajlo E2 89 2024

use itertools::Itertools;
use std::collections::HashMap;
use std::time::Instant;

fn main(){
	let start = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let city_num = &args[1].parse::<i32>().unwrap(); 

    let data = include_str!("../input.txt");

    let mut city_index = HashMap::new();
    let mut index = 0;
    
    let file = Instant::now();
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
    let duration = file.elapsed();
    println!("file {:?}",duration);
    
    
    let perm = Instant::now();
    let cities: Vec<i32> = (1..*city_num).collect();
    let mut permutations: Vec<Vec<&i32>> = cities.iter().permutations(cities.len()).collect();
    let duration = perm.elapsed();
    println!("perm {:?}",duration);
    
    let pad = Instant::now();
    for perm in &mut permutations{
        perm.insert(0,&0);
        perm.push(&0);
    }
    let duration = pad.elapsed();
    println!("pad {:?}",duration);
    
    let calc = Instant::now();
    let mut min_dist = calculate_distance(&permutations[0],&distance_matrix);
    let mut route = &permutations[0];
    for perm in &permutations{
        let distance = calculate_distance(&perm,&distance_matrix);
        if distance < min_dist{
            min_dist = distance;
            route = &perm;
        }
    }
    let duration = calc.elapsed();
    println!("calc {:?}",duration);
        
    println!("{:?}",min_dist);
    println!("{:?}",route);
    let duration = start.elapsed();
    println!("all {:?}",duration);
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
