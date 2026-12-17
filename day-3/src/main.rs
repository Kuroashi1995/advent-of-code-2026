use std::{fs, io, num::TryFromIntError};

fn main() -> Result<(), ValidErrors> {
    let grid = match input_to_grid() {
        Ok(grid) => grid,
        Err(_) => return Err(ValidErrors::IoError(())),
    };
    println!("rows: {}, cols in row 0: {}", grid.iter().len(), grid.first().map_or(0, Vec::len));
    //debug print
    // println!("{:#?}", grid);
    let mut total_squares = 0;
    for (rix, row) in grid.iter().enumerate() {
        for (cix, item) in row.iter().enumerate() {
            if *item == 1 {
                total_squares += match check_squares((rix as u32, cix as u32), &grid) {
                    Ok(squares) => squares,
                    Err(try_err) => return Err(ValidErrors::TryError(try_err))
                }
            }
        }
    }

    println!("Total squares: {}", total_squares);
    Ok(())
}

#[derive(Debug)]
enum ValidErrors {
    IoError(()),
    TryError(std::num::TryFromIntError)
}

fn input_to_grid() -> io::Result<Vec<Vec<u8>>> {
    let input = fs::read_to_string("input.txt")?;
    let mut grid: Vec<Vec<u8>> = Vec::new();
    grid.push(Vec::new());
    let mut current_row = 0;
    for ch in input.chars() {
        if ch == '#' {
            grid[current_row].push(1);
        } else if ch == '\n' {
            grid.push(Vec::new());
            current_row += 1;
        } else {
            grid[current_row].push(0);
        }
    }
    grid.pop();
    Ok(grid)
}


fn check_squares(coords: (u32, u32), grid: &Vec<Vec<u8>> ) -> Result<u32, TryFromIntError> {
    println!("Current coords: {:?}", coords);
    let grid_max_coord = u32::try_from(grid.iter().len())? - 1;
    println!("grid max coord: {}", grid_max_coord);
    let variance_iterator = 1..((grid_max_coord - coords.0).min(grid_max_coord - coords.1) + 1);
    println!("variance upper value: {}", grid_max_coord - coords.0);
    let mut square_count = u32::default();
    if variance_iterator.is_empty() {
        Ok(square_count)
    } else {
        for variance in variance_iterator {
            println!("New variance: {}", variance);
            if grid[(coords.0 + variance) as usize][(coords.1 + variance) as usize] == 1 &&
                grid[(coords.0 + variance) as usize][(coords.1) as usize] == 1 &&
                    grid[(coords.0) as usize][(coords.1 + variance) as usize] == 1 {
                        println!("Square found!");
                        println!("Square corners: {:?}, {:?}, {:?}, {:?}", coords, (coords.0 + variance, coords.1),(coords.0, coords.1 + variance), (coords.0 + variance, coords.1 + variance));
                        square_count += 1;
            }
        }
        Ok(square_count)
    }
}
