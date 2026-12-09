use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use crate::args::NewCommand;
use crate::bundle::{TypstSource, collect_typst_sources};
use crate::config::{BuildConfig, WeibianConfig};
use crate::error::StrResult;

use ecow::EcoString;
use typst::syntax::{SyntaxNode, ast, parse};
use typst_syntax::ast::{Args, AstNode, Expr, FuncCall, Ident, Named, ShowRule, Str};

#[derive(Debug)]
struct NewConfig {
    files: Vec<TypstSource>,
    input_dir: PathBuf,
}

fn make_new_config(command: &NewCommand, config: &WeibianConfig) -> StrResult<NewConfig> {
    let build_config = BuildConfig::from(&command.args, config)?;
    let files = collect_typst_sources(&build_config.input_directory, &build_config.input_filters)?;
    let files = files
        .iter()
        .cloned()
        .map(|file| TypstSource {
            root_relative: file.root_relative.chars().skip(1).collect(),
            // removes the / from the beginning to make the path relative
        })
        .collect();

    let input_dir = build_config
        .input_directory
        .into_string()
        .map_err(|_| EcoString::from("could not convert path_buf to string"))
        .map(|str| PathBuf::from(str + "/"))?; // Adds the / to the end of the input directory

    Ok(NewConfig {
        files: files,
        input_dir,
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

pub fn get_identifiers(contents: SyntaxNode) -> Vec<EcoString> {
    contents
        .children()
        // Only consider expressions that are ShowRules and at its contents
        // [ShowRule 1, ShowRule 2 ...]
        .filter(|child| child.is::<ShowRule>())
        .flat_map(|child| child.children())
        // Only look at the function call with name "template"
        // [FuncCall1 (name: template), FuncCall2 (name:template), ...]
        .filter(|child| child.is::<FuncCall>())
        .filter(|fc| {
            fc.children()
                .filter(|fcc| fcc.is::<Ident>())
                .any(|fcc| fcc.leaf_text() == "template")
        })
        // Focus on its named arguments
        // [Author1, Ident1, Date1, Author2, Ident2 ...]
        .flat_map(|tfc| tfc.children())
        .filter(|ch| ch.is::<Args>())
        .flat_map(|tfc| tfc.children())
        .filter(|ch| ch.is::<Named>())
        // Only look at Idents
        // [Ident1, Ident2, ...]
        .filter(|arg| {
            arg.children()
                .filter(|child| child.is::<Ident>())
                .any(|child| child.leaf_text() == "identifier")
        })
        // Get the Identifiers
        // [0001, 0002, ....]
        .flat_map(|arg| arg.children())
        .filter(|child| child.is::<Str>())
        .map(|strng| strng.leaf_text())
        // remove stupid quotes
        .map(|strng| strng.strip_circumfix("\"", "\""))
        .flatten() // Remove Option wrapping
        .map(|s| EcoString::from(s))
        .collect()
}

fn idents_in_use(ncfg: NewConfig) -> StrResult<Vec<EcoString>> {
    let files = ncfg.files.iter().map(|file| {
        let mut long_file = PathBuf::from(ncfg.input_dir.clone());
        long_file.push(file.root_relative.clone());
        long_file
    });

    let mut contents = vec![];
    for file in files {
        let content =
            fs::read_to_string(file).map_err(|_| EcoString::from("Could not read the file"))?;
        let content: SyntaxNode = parse(&content);
        contents.push(content);
    }

    let identifiers: Vec<EcoString> = contents
        .iter()
        .map(|content| get_identifiers(content.clone()))
        .flatten()
        .collect();
    Ok(identifiers)
}

pub fn new(command: &NewCommand, config: &WeibianConfig) -> StrResult<()> {
    let _ncfg = make_new_config(command, config)?;

    println!("{_ncfg:?}\n");

    let idents = idents_in_use(_ncfg)?;
    println!("{idents:?}\n");

    let new_idnet = new_ident(idents)?;
    println!("{new_idnet:?}");

    Ok(())
}
