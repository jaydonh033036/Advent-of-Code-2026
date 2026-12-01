use std::collections::HashMap;
fn format_data (long_string: String) -> Vec<u64> {
    long_string.lines().map(|line| line.trim().parse().unwrap()).collect()
}

fn hash_map_ids (id_vals: Vec<u64>) -> HashMap<u64, u64> {
    let mut id_amounts : HashMap<u64, u64> = HashMap::new();

    for id in id_vals {
        if let Some(val) = id_amounts.get_mut(&id) {
            *val += 1;
        } else {
            id_amounts.insert(id, 1);
        }
    }
    id_amounts
}

fn max_3 (id_amounts : &HashMap<u64, u64>) -> [u64; 3] {
    let mut max_ids : [u64; 3] = [0; 3];
    let mut max_counts: [u64; 3] = [0; 3];

    for (&id, &amount) in id_amounts {

        if amount > max_counts[2] {
            max_ids[0] = max_ids[1];
            max_ids[1] = max_ids[2];
            max_ids[2] = id;

            max_counts[0] = max_counts[1];
            max_counts[1] = max_counts[2];
            max_counts[2] = amount;
        }
        else if amount > max_counts[1] {
            max_ids[0] = max_ids[1];
            max_ids[1] = id;

            max_counts[0] = max_counts[1];
            max_counts[1] = amount;
        }
        else if amount > max_counts[0] {
            max_ids[0] = id;

            max_counts[0] = amount;
        }
    }

    max_ids
}

fn min_3 (id_amounts : &HashMap<u64, u64>) -> [u64; 3] {
    let mut max_ids : [u64; 3] = [10000; 3];
    let mut max_counts: [u64; 3] = [10000; 3];

    for (&id, &amount) in id_amounts {

        if amount < max_counts[2] {
            max_ids[0] = max_ids[1];
            max_ids[1] = max_ids[2];
            max_ids[2] = id;

            max_counts[0] = max_counts[1];
            max_counts[1] = max_counts[2];
            max_counts[2] = amount;
        }
        else if amount < max_counts[1] {
            max_ids[0] = max_ids[1];
            max_ids[1] = id;

            max_counts[0] = max_counts[1];
            max_counts[1] = amount;
        }
        else if amount < max_counts[0] {
            max_ids[0] = id;

            max_counts[0] = amount;
        }
    }

    max_ids
}

pub fn solution (input : String) -> (u64, u64) {
    let data = format_data(input);

    let id_amounts = hash_map_ids(data);

    let max_ids = max_3(&id_amounts);

    let min_ids = min_3(&id_amounts);

    let mut max_prod: u64 = 1;
    for id in max_ids {
        max_prod *= id;
    }

    let mut min_prod: u64 = 1;
    for id in min_ids {
        min_prod *= id;
    }

    (max_prod, min_prod)
}