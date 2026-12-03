//! Which background programs also start with Windows.
//!
//! Windows keeps one command line per auto-start program in its Run keys, and
//! that line is often a launcher rather than the process that ends up running
//! (`Update.exe --processStart Discord.exe`). So every executable token in the
//! command is kept, not only the first one, which is what lets a running
//! `Discord.exe` be recognised as an auto-start program.

use std::collections::BTreeSet;

/// Lower-cased executable names mentioned by the given command lines, sorted
/// and free of duplicates.
pub fn exe_tokens(commands: &[String]) -> Vec<String> {
    let mut tokens = BTreeSet::new();

    for command in commands {
        for raw in command.split_whitespace() {
            let trimmed = raw.trim_matches(|character| character == '"' || character == '\'');
            let name = trimmed
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or(trimmed)
                .to_ascii_lowercase();

            if name.len() > 4 && name.ends_with(".exe") {
                tokens.insert(name);
            }
        }
    }

    tokens.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_launchers_as_well_as_the_program() {
        let commands = vec![
            r#""C:\Users\me\AppData\Local\Discord\Update.exe" --processStart Discord.exe"#.to_owned(),
            r#""C:\Program Files\Steam\steam.exe" -silent"#.to_owned(),
            r#""C:\Program Files (x86)\Microsoft\EdgeWebView\msedgewebview2.exe" --no-startup-window"#.to_owned(),
        ];

        let tokens = exe_tokens(&commands);
        assert!(tokens.contains(&"update.exe".to_owned()));
        assert!(tokens.contains(&"discord.exe".to_owned()));
        assert!(tokens.contains(&"steam.exe".to_owned()));
        assert!(tokens.contains(&"msedgewebview2.exe".to_owned()));
        assert!(!tokens.contains(&"--processstart".to_owned()));
        assert!(!tokens.contains(&"".to_owned()));
    }

    #[test]
    fn ignores_flags_and_duplicates() {
        let commands = vec![
            "C:\\Tools\\app.exe --minimised".to_owned(),
            "C:\\Other\\APP.EXE".to_owned(),
            "--hidden".to_owned(),
        ];

        assert_eq!(exe_tokens(&commands), vec!["app.exe".to_owned()]);
        assert!(exe_tokens(&[]).is_empty());
    }

    #[test]
    fn reads_forward_slashes_and_bare_names() {
        let commands = vec!["C:/Games/tool.exe".to_owned(), "plain.exe".to_owned()];
        assert_eq!(
            exe_tokens(&commands),
            vec!["plain.exe".to_owned(), "tool.exe".to_owned()]
        );
    }
}
