use std::collections::HashMap;

fn main() {
    //initialize input
    //1: 6
    //2: 4
    //3: 3
    //4: 3
    let input = [ 1, 2, 3, 1, 2, 2, 3, 1, 1, 1, 4, 4, 1, 2, 3, 4 ];
    let input_iterator = input.iter();

    //initialize hash map
    let mut entries: HashMap<i32, i32> = HashMap::new();

    let mut low = 0;
    let mut mid = 0;
    let mut top = 0;

    //iterate over array and save indexes, if exists up 1, else add key with value 1
    for &id in input_iterator {
        println!(">> ---- <<");
        println!("Id: {}", id);
        println!("------------");
        let current_count = {
            let appearances = entries.entry(id).or_insert(0);
            *appearances += 1;
            *appearances
        };
        println!("Current value: {}", current_count);

        match current_count {
            val if val >= entries.get(&top).copied().unwrap_or(0) => {
                println!("assigning to top");
                if top == id {
                } else {
                    low = mid;
                    mid = top;
                    top = id;
                }
            },
            val if val >= entries.get(&mid).copied().unwrap_or(0) => {
                println!("assigning to mid");
                if mid == id {
                } else {
                    low = mid;
                    mid = id;
                }
            },
            val if val >= entries.get(&low).copied().unwrap_or(0) => {
                println!("assigning to low");
                low = id;
            },
            _ => {}
        }
        println!("Top: {}", top);
        println!("Mid: {}", mid);
        println!("Low: {}", low);
    }
    println!("Resultado final: {}", top*mid*low)
}
