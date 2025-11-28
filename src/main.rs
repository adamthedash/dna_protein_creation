pub mod amino;
pub mod nucleotide;
pub mod spliceosome;

use std::io::Read;

use crate::spliceosome::Splice;
use amino::Amino;
use clap::{Parser, Subcommand};
use nucleotide::Nucleotide;

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// DNA + RNA Polymerase -> mRNA
    Transcribe,
    /// mRNA -> Amino acids
    Translate,
    /// Split into Open Reading Frames
    Chop,
    /// Splicosome
    Splice,
}

fn transcribe(dna: &str) {
    use Nucleotide::*;

    // Parse acids
    let parsed = dna.chars().map(Nucleotide::from);

    // Get RNA Polymerase to transcribe it
    let transcribed = parsed.map(|acid| match acid {
        A => U,
        C => G,
        G => C,
        T => A,
        U => panic!("DNA cannot have U"),
    });

    // Serialise
    let mrna = transcribed.map(char::from).collect::<String>();
    print!("{}", mrna);
}

fn translate(mrna: &str) {
    // Parse the string of mRNA
    let parsed = mrna.chars().map(Nucleotide::from).collect::<Vec<_>>();

    // Chunk into codon sctions
    let codons = parsed.chunks_exact(3);

    // Map sections into their corresponding amino acids
    use Nucleotide::*;
    let acids = codons.map(|codon| {
        match codon {
            // Alanine
            [G, C, U | C | A | G] => Amino::A,
            // Arginine
            [C, G, U | C | A | G] => Amino::R,
            [A, G, A | G] => Amino::R,
            // Asparagine
            [A, A, U | C] => Amino::N,
            // Aspartic acid
            [G, A, U | C] => Amino::D,
            // Cysteine
            [U, G, U | C] => Amino::C,
            // Glutamic acid
            [G, A, A | G] => Amino::E,
            // Glutamine
            [C, A, A | G] => Amino::Q,
            // Glycine
            [G, G, U | C | A | G] => Amino::G,
            // Histidine
            [C, A, U | C] => Amino::H,
            // Isoleucine
            [A, U, U | C | A] => Amino::I,
            // Leucine
            [U, U, A | G] => Amino::L,
            [C, U, U | C | A | G] => Amino::L,
            // Lysine
            [A, A, A | G] => Amino::K,
            // Methionine [START]
            [A, U, G] => Amino::M,
            // Phenylalanine
            [U, U, U | C] => Amino::F,
            // Proline
            [C, C, U | C | A | G] => Amino::P,
            // Serine
            [U, C, U | C | A | G] => Amino::S,
            [A, G, U | C] => Amino::S,
            // Threonine
            [A, C, U | C | A | G] => Amino::T,
            // Tryptophan
            [U, G, G] => Amino::W,
            // Tyrosine
            [U, A, U | C] => Amino::Y,
            // Valine
            [G, U, U | C | A | G] => Amino::V,
            // STOP codons
            [U, A, A | G] => Amino::X,
            [U, G, A] => Amino::X,
            _ => panic!("Invalid Codon!"),
        }
    });

    let serialised = acids.map(char::from).collect::<String>();
    print!("{}", serialised);
}

fn splice(pre_mrna: &str) {
    // Parse the string of pre-mRNA
    let parsed = pre_mrna.chars().map(Nucleotide::from);

    // Remove introns
    let spliced = parsed.splice();

    let sequence = spliced.map(char::from).collect::<String>();
    print!("{}", sequence);
}

fn chop(input: &str) {
    // Parse
    let aminos = input.chars().map(Amino::from);

    // Accumulate Open Reading Frames
    let (orfs, _) = aminos.fold(
        (vec![], None),
        |(mut orfs, mut acc): (_, Option<Vec<Amino>>), amino| {
            acc = match (acc, amino) {
                // End the current ORF
                (Some(mut acc), Amino::X) => {
                    acc.push(Amino::X);
                    orfs.push(acc);
                    None
                }
                // Add the amino to the current protein being created
                (Some(mut acc), amino) => {
                    acc.push(amino);
                    Some(acc)
                }
                // Start a new ORF
                (None, Amino::M) => Some(vec![Amino::M]),
                // Between ORF, discard
                (None, _) => None,
            };

            (orfs, acc)
        },
    );

    for orf in orfs {
        let serialised = orf.into_iter().map(char::from).collect::<String>();
        println!("{}", serialised);
    }
}

fn main() {
    let cli = Cli::parse();

    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    match cli.command {
        Commands::Transcribe => {
            transcribe(&input);
        }
        Commands::Translate => translate(&input),
        Commands::Splice => splice(&input),
        Commands::Chop => chop(&input),
    };
}
