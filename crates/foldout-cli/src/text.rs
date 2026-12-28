//! Layout of the plain text output.

/// `12345` → `12,345`.
pub fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", count(n), if n == 1 { one } else { many })
}

/// Section title, preceded by an empty line.
pub fn section(out: &mut String, title: &str) {
    out.push_str(&format!("\n{title}\n"));
}

/// Adds `text` with a margin on each line.
pub fn indented(out: &mut String, text: &str, margin: &str) {
    for line in text.lines() {
        out.push_str(format!("{margin}{line}").trim_end());
        out.push('\n');
    }
}

/// Columns aligned on the longest cell. The last one is not padded.
pub fn table(out: &mut String, rows: &[Vec<String>], margin: &str) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|c| {
            rows.iter()
                .filter_map(|r| r.get(c))
                .map(|s| s.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    for row in rows {
        let mut line = margin.to_owned();
        for (cell, width) in row.iter().zip(&widths) {
            line.push_str(cell);
            line.push_str(&" ".repeat(width - cell.chars().count() + 2));
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(
            [0, 999, 1000, 1234567].map(count),
            ["0", "999", "1,000", "1,234,567"]
        );
        assert_eq!(plural(1, "link", "links"), "1 link");
    }

    #[test]
    fn columns() {
        let mut out = String::new();
        table(
            &mut out,
            &[vec!["é".into(), "x".into()], vec!["abc".into(), "y".into()]],
            " ",
        );
        assert_eq!(out, " é    x\n abc  y\n");
    }
}
