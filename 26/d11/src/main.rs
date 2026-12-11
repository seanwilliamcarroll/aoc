use common::{get_input_file, read_from_file};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Range {
    // Representing the range [lo, hi] inclusive
    lo: i64,
    hi: i64,
}

impl Range {
    fn new(a: i64, b: i64) -> Self {
        if a > b {
            Self { lo: b, hi: a }
        } else {
            Self { lo: a, hi: b }
        }
    }

    fn try_union(range_a: Self, range_b: Self) -> Option<Self> {
        let (low_range, high_range) = if range_a.lo < range_b.lo {
            (range_a, range_b)
        } else {
            (range_b, range_a)
        };
        if low_range.lo <= high_range.lo && (low_range.hi + 1) >= high_range.lo {
            Some(Self {
                lo: low_range.lo,
                hi: low_range.hi.max(high_range.hi),
            })
        } else {
            None
        }
    }

    fn is_less_than_or_equal(self, value: i64) -> Option<Self> {
        // Return a range that satisfies [lo, hi] <= value
        if self.lo > value {
            None
        } else {
            Some(Self {
                lo: self.lo,
                hi: value.min(self.hi),
            })
        }
    }

    fn is_greater_than_or_equal(self, value: i64) -> Option<Self> {
        // Return a range that satisfies [lo, hi] >= value
        if self.hi < value {
            None
        } else {
            Some(Self {
                lo: self.lo.max(value),
                hi: self.hi,
            })
        }
    }

    fn is_less_than(self, value: i64) -> Option<Self> {
        self.is_less_than_or_equal(value - 1)
    }

    fn is_greater_than(self, value: i64) -> Option<Self> {
        self.is_greater_than_or_equal(value + 1)
    }

    fn size(self) -> i64 {
        self.hi - self.lo + 1
    }
}

impl Ord for Range {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.lo.cmp(&other.lo)
    }
}

impl PartialOrd for Range {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn merge_ranges(ranges: &mut Vec<Range>) {
    if ranges.is_empty() {
        return;
    }
    let mut new_ranges = vec![];
    ranges.sort();
    ranges.reverse();

    let mut prev_range = ranges.pop().expect("Already checked size");

    while let Some(range) = ranges.pop() {
        if let Some(new_range) = Range::try_union(prev_range, range) {
            prev_range = new_range;
        } else {
            new_ranges.push(prev_range);
            prev_range = range;
        }
    }
    new_ranges.push(prev_range);

    std::mem::swap(&mut new_ranges, ranges);
}

enum Cond {
    LessThan,
    GreaterThan,
}

impl Cond {
    fn from_str(input: &str) -> Self {
        match input {
            ">" => Self::GreaterThan,
            "<" => Self::LessThan,
            other => panic!("Shouldn't see: {other}"),
        }
    }

    fn do_compare(&self, accumulator: i64, input: i64) -> bool {
        match self {
            Self::LessThan => accumulator < input,
            Self::GreaterThan => accumulator > input,
        }
    }

    // fn to_str(&self) -> &'static str {
    //     match self {
    //         Self::LessThan => "<",
    //         Self::GreaterThan => ">",
    //     }
    // }
}

enum Instruction {
    CondAdd(i64, Cond, i64),
    Add(i64),
    CondSub(i64, Cond, i64),
    Sub(i64),
}

impl Instruction {
    fn from_line(line: &str) -> Self {
        let words = line.split_whitespace().collect::<Vec<_>>();

        if words[2] == "acc" {
            let to_add = words[4].parse::<i64>().expect("Bad parsing");
            if words.len() == 9 {
                Self::CondAdd(
                    to_add,
                    Cond::from_str(words[7]),
                    words[8].parse::<i64>().expect("Bad parsing"),
                )
            } else {
                Self::Add(to_add)
            }
        } else {
            let to_sub = words[2].parse::<i64>().expect("Bad parsing");
            if words.len() == 9 {
                Self::CondSub(
                    to_sub,
                    Cond::from_str(words[7]),
                    words[8].parse::<i64>().expect("Bad parsing"),
                )
            } else {
                Self::Sub(to_sub)
            }
        }
    }

    // fn print(&self) {
    //     match self {
    //         Self::Add(to_add) => println!("acc = acc + {to_add}"),
    //         Self::Sub(to_sub) => println!("acc = {to_sub} - acc"),
    //         Self::CondAdd(to_add, cond, to_compare) => {
    //             println!("acc = acc + {to_add} if acc {} {to_compare}", cond.to_str())
    //         }
    //         Self::CondSub(to_sub, cond, to_compare) => {
    //             println!("acc = {to_sub} - acc if acc {} {to_compare}", cond.to_str())
    //         }
    //     }
    // }

    fn execute(&self, accumulator: i64) -> i64 {
        match self {
            Self::Add(to_add) => accumulator + to_add,
            Self::Sub(to_sub) => to_sub - accumulator,
            Self::CondAdd(to_add, cond, to_compare) => {
                if cond.do_compare(accumulator, *to_compare) {
                    accumulator + to_add
                } else {
                    accumulator
                }
            }
            Self::CondSub(to_sub, cond, to_compare) => {
                if cond.do_compare(accumulator, *to_compare) {
                    to_sub - accumulator
                } else {
                    accumulator
                }
            }
        }
    }

    fn execute_in_reverse(&self, output: Range) -> (Option<Range>, Option<Range>) {
        match self {
            Self::Add(to_add) => (
                Some(Range::new(output.lo - to_add, output.hi - to_add)),
                None,
            ),
            Self::Sub(to_sub) => (
                Some(Range::new(to_sub - output.lo, to_sub - output.hi)),
                None,
            ),
            Self::CondAdd(to_add, cond, to_compare) => {
                // Is there a value cond to_compare that makes the output possible?

                // Assume branch was taken, what would accumulator have been to get this output?
                // If not taken, accumulator would be output
                // (only if output does NOT satisfy cond)

                let compare_func = match cond {
                    Cond::LessThan => Range::is_less_than,
                    Cond::GreaterThan => Range::is_greater_than,
                };

                let anti_compare_func = match cond {
                    Cond::LessThan => Range::is_greater_than_or_equal,
                    Cond::GreaterThan => Range::is_less_than_or_equal,
                };

                let not_taken = anti_compare_func(output, *to_compare);

                let assumed_taken = Range::new(output.lo - to_add, output.hi - to_add);
                let taken = compare_func(assumed_taken, *to_compare);
                (taken, not_taken)
            }
            Self::CondSub(to_sub, cond, to_compare) => {
                let compare_func = match cond {
                    Cond::LessThan => Range::is_less_than,
                    Cond::GreaterThan => Range::is_greater_than,
                };

                let anti_compare_func = match cond {
                    Cond::LessThan => Range::is_greater_than_or_equal,
                    Cond::GreaterThan => Range::is_less_than_or_equal,
                };

                let not_taken = anti_compare_func(output, *to_compare);

                let assumed_taken = Range::new(to_sub - output.lo, to_sub - output.hi);
                let taken = compare_func(assumed_taken, *to_compare);
                (taken, not_taken)
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let instructions = raw_lines
        .iter()
        .map(|line| Instruction::from_line(line))
        .collect::<Vec<Instruction>>();

    let mut accumulator = 2026;

    for instruction in &instructions {
        accumulator = instruction.execute(accumulator);
    }

    println!("Accumulator: {accumulator}");

    let mut possible_outputs = vec![];
    possible_outputs.push(Range::new(2026, 2026));

    let mut next_possible_outputs = vec![];
    for instruction in instructions.iter().rev() {
        next_possible_outputs.clear();
        merge_ranges(&mut possible_outputs);
        for possible_output in &possible_outputs {
            let (branch_a, branch_b) = instruction.execute_in_reverse(*possible_output);
            if let Some(value) = branch_a {
                next_possible_outputs.push(value);
            }
            if let Some(value) = branch_b {
                next_possible_outputs.push(value);
            }
        }
        std::mem::swap(&mut possible_outputs, &mut next_possible_outputs);
    }
    merge_ranges(&mut possible_outputs);

    let mut sum = 0;
    for value in &possible_outputs {
        sum += value.size();
    }
    println!("Number possible: {}", sum);

    Ok(())
}
