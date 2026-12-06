use util::fs_helper::*;

fn main() {
    let mut forest: Vec<Vec<char>> = Vec::new();

    let str = read_file_to_string("d3/input.txt");
    let lines: Vec<&str> = str.split_terminator('\n').collect();
    for line in lines {
        let chars: Vec<char> = line.chars().collect();
        forest.push(chars);
    }

    let mut total_squares = 0;

    for y in 0..forest.len() {
        let row = &forest[y];
        for x in 0..row.len() {
            let current_tile = row[x];
            // find a starting tree
            if current_tile != '#' {
                continue;
            }

            // starting on the next tile, check every tile below and to the right for another tree.
            let mut seek_x = x + 1;
            while seek_x < row.len() {
                let mut seek_y = y;
                while seek_y < forest.len() {
                    // we found another tree!
                    if forest[seek_y][seek_x] == '#' {
                        // vector distance from the first tree (x, y) to second tree (seek_x, seek_y)
                        let square_x = seek_x - x;
                        let square_y = seek_y - y;

                        // bounds checks
                        if (seek_y + square_x) >= forest.len()
                            || (y + square_x) >= forest.len()
                            || square_x > seek_x
                            || square_y > x
                        {
                            seek_y += 1;
                            continue;
                        }
                        
                        // check the other 2 corners of the square
                        if forest[seek_y + square_x][seek_x - square_y] == '#'
                            && forest[y + square_x][x - square_y] == '#'
                        {
                            total_squares += 1;
                        }
                    }
                    seek_y += 1;
                }
                seek_x += 1;
            }
        }
    }

    println!("The total number of squares is {:?}", total_squares);
}
