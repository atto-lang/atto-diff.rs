use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::{BTreeMap, BTreeSet};
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let (mut old, mut new) = (BTreeMap::new(), BTreeMap::new());
    for (line, f) in rows(input) {
        let [side, id, name, sig, hash] = f.as_slice() else {
            return Err(format!("line {line}: invalid symbol record"));
        };
        let map = match *side {
            "old" => &mut old,
            "new" => &mut new,
            _ => return Err(format!("line {line}: invalid side")),
        };
        if map.insert(*id, (*name, *sig, *hash)).is_some() {
            return Err(format!("line {line}: duplicate ID"));
        }
    }
    let ids: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    let mut out = String::new();
    for id in ids {
        match (old.get(id), new.get(id)) {
            (Some((a, sa, ha)), Some((b, sb, hb))) => {
                if a != b {
                    out.push_str(&format!("{id} renamed {a} -> {b}\n"))
                }
                if sa != sb {
                    out.push_str(&format!("{id} signature {sa} -> {sb}\n"))
                }
                if ha != hb {
                    out.push_str(&format!("{id} implementation changed\n"))
                }
            }
            (Some((name, _, _)), None) => out.push_str(&format!("{id} removed {name}\n")),
            (None, Some((name, _, _))) => out.push_str(&format!("{id} added {name}\n")),
            _ => unreachable!("IDs come from at least one side"),
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../examples/input.txt"), &[]).unwrap(), "id1 renamed get -> read\nid2 signature i64 -> i32\nid2 implementation changed\nid3 added open\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("new id x void h1\nnew id y void h2", &[]).is_err());
    }
}
