use std::{env, fs, path::PathBuf, str::FromStr};

use biome_formatter::{IndentStyle, IndentWidth, LineEnding, LineWidth};
use biome_json_formatter::context::{JsonFormatOptions, TrailingCommas};
use biome_json_parser::JsonParserOptions;
use quickentity_rs::{apply_patch, generate_patch};

/// Format the given JSON, if small enough. Otherwise return the given string as is.
pub fn format_json(data: String) -> String {
    if data.len() < 1024 * 1024 {
        biome_json_formatter::format_node(
            JsonFormatOptions::new()
                .with_indent_style(IndentStyle::Tab)
                .with_indent_width(IndentWidth::from(4))
                .with_line_ending(LineEnding::Lf)
                .with_line_width(LineWidth::from_str("75").unwrap())
                .with_trailing_commas(TrailingCommas::None),
            &biome_json_parser::parse_json(
                &data,
                JsonParserOptions {
                    allow_comments: true,
                    allow_trailing_commas: true,
                },
            )
            .syntax(),
        )
        .expect("Couldn't format with Biome")
        .print()
        .expect("Couldn't print formatted JSON")
        .into_code()
    } else {
        data
    }
}

fn main() {
    let base = PathBuf::from(env::args().nth(1).expect("Missing argument: base"));

    let ours = PathBuf::from(env::args().nth(2).expect("Missing argument: ours"));

    let theirs = PathBuf::from(env::args().nth(3).expect("Missing argument: theirs"));

    let base_entity: quickentity_rs::entity::Entity =
        serde_json::from_slice(&fs::read(&base).expect("Couldn't read base"))
            .expect("Couldn't parse base");

    let ours_entity: quickentity_rs::entity::Entity =
        serde_json::from_slice(&fs::read(&ours).expect("Couldn't read ours"))
            .expect("Couldn't parse ours");

    let mut theirs_entity: quickentity_rs::entity::Entity =
        serde_json::from_slice(&fs::read(&theirs).expect("Couldn't read theirs"))
            .expect("Couldn't parse theirs");

    let patch = generate_patch(&base_entity, &ours_entity).expect("Couldn't generate patch");

    apply_patch(&mut theirs_entity, patch, |diag| {
        eprintln!("QN warning: {diag}");
    })
    .expect("Couldn't apply patch");

    fs::write(
        ours,
        format_json(
            serde_json::to_string(&theirs_entity).expect("Couldn't serialize merged entity"),
        ),
    )
    .expect("Couldn't write merged entity");
}
