use std::collections::HashSet;
use std::path::PathBuf;

use crate::args::NewCommand;
use crate::bundle::{TypstSource, collect_typst_sources};
use crate::config::{BuildConfig, WeibianConfig};
use crate::error::StrResult;

use ecow::EcoString;

#[derive(Debug)]
struct NewConfig {
    files: Vec<TypstSource>,
    input_dir: PathBuf,
    output_dir: PathBuf,
}

fn make_new_config(command: &NewCommand, config: &WeibianConfig) -> StrResult<NewConfig> {
    let build_config = BuildConfig::from(&command.args, config)?;
    let files = collect_typst_sources(&build_config.input_directory, &build_config.input_filters)?;

    Ok(NewConfig {
        files: files,
        input_dir: build_config.input_directory,
        output_dir: build_config.output_directory,
    })
}

fn attach(str: EcoString, ch: char) -> EcoString {
    let mut str1 = str.clone();
    str1.push(ch);
    str1
}

fn new_ident(taken: Vec<EcoString>) -> StrResult<EcoString> {
    let identifier_chars: _ = ('0'..='9').chain('A'..='Z');

    let identifiers: HashSet<EcoString> = identifier_chars
        .clone()
        .map(|ch| EcoString::from(ch))
        .flat_map(|strn| {
            identifier_chars
                .clone()
                .map(move |ch| attach(strn.clone(), ch))
        })
        .flat_map(|strn| {
            identifier_chars
                .clone()
                .map(move |ch| attach(strn.clone(), ch))
        })
        .flat_map(|strn| {
            identifier_chars
                .clone()
                .map(move |ch| attach(strn.clone(), ch))
        })
        .collect();
    let taken = HashSet::from_iter(taken.iter().cloned());

    let mut diff = identifiers.difference(&taken);

    diff.next()
        .cloned()
        .ok_or(EcoString::from("All default identifiers are used up"))
}

pub fn new(command: &NewCommand, config: &WeibianConfig) -> StrResult<()> {
    let _ncfg = make_new_config(command, config)?;

    let identifier_chars: _ = ('0'..='9').chain('A'..='Z');

    let identifiers = identifier_chars
        .clone()
        .map(|ch| EcoString::from(ch))
        .flat_map(|strn| {
            identifier_chars
                .clone()
                .map(move |ch| attach(strn.clone(), ch))
        })
        .flat_map(|strn| {
            identifier_chars
                .clone()
                .map(move |ch| attach(strn.clone(), ch))
        })
        .flat_map(|strn| {
            identifier_chars
                .clone()
                .map(move |ch| attach(strn.clone(), ch))
        });

    println!("{:?}", new_ident(vec![]));
    println!("{:?}", new_ident(vec![EcoString::from("0000")]));
    println!("{:?}", new_ident(identifiers.collect()));
    println!("");
    println!("{:?}", _ncfg);
    println!("{:?}", config);

    Ok(())
}

    // let var = NewConfig {
    //     files: vec![
    //         TypstSource {
    //             root_relative: "/@@0007--how-to-set-up-weibian.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/@@0008--writing-in-weibian.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/@@0009--use-emacs-denote-package-to-write-in-weibian.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/@@000A--weibian-blog.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/@@hanwenguo==Person--hanwen-guo.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/@@index==Software--weibian.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@0000--design-thoughts-of-weibian.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@0001--typst-finds-a-sweet-spot-for-taking-scientific-notes.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@0002--taking-scientific-notes-need-modular-reusable-snippets-for-mathematics.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@0003--taking-scientific-notes-needs-full-power-mathematical-typesetting.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@0004--markdown-is-not-suitable-for-scientific-content-producing.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@0005--pure-latex-is-not-suitable-for-scientific-content-producing.typ",
    //         },
    //         TypstSource {
    //             root_relative: "/blog/@@000B--typst-is-an-awkward-choice-for-static-site-generators-yet.typ",
    //         },
    //     ],
    //     input_dir: "typ",
    //     output_dir: "dist",
    // };
