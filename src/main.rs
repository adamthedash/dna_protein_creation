use std::{io::Read, str::FromStr};

use clap::{Parser, Subcommand};
use strum::{Display, EnumString};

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
}

/// For both DNA & RNA
enum Nucleotides {
    A,
    C,
    G,
    T,
    U,
}

impl From<char> for Nucleotides {
    fn from(value: char) -> Self {
        use Nucleotides::*;
        match value {
            'A' => A,
            'C' => C,
            'G' => G,
            'T' => T,
            'U' => U,
            _ => panic!("Invalid Nucleic Acid Letter: {:?}", value),
        }
    }
}

impl From<Nucleotides> for char {
    fn from(val: Nucleotides) -> Self {
        use Nucleotides::*;
        match val {
            A => 'A',
            C => 'C',
            G => 'G',
            T => 'T',
            U => 'U',
        }
    }
}

fn transcribe(dna: &str) {
    use Nucleotides::*;

    // Parse acids
    let parsed = dna.chars().map(Nucleotides::from);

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

#[derive(Debug, EnumString, Display)]
enum Amino {
    Ala,
    Arg,
    Asn,
    Asp,
    Cys,
    Glu,
    Gln,
    Gly,
    His,
    Ile,
    Leu,
    Lys,
    Met, // Start
    Phe,
    Pro,
    Ser,
    Thr,
    Trp,
    Tyr,
    Val,
    Stp, // Stop
}

fn translate(mrna: &str) {
    // Parse the string of mRNA
    let parsed = mrna.chars().map(Nucleotides::from).collect::<Vec<_>>();

    // Chunk into codon sctions
    let codons = parsed.chunks_exact(3);

    // Map sections into their corresponding amino acids
    use Amino::*;
    use Nucleotides::*;
    let mut acids = codons.map(|codon| {
        match codon {
            // Alanine
            [G, C, U | C | A | G] => Ala,

            // Arginine
            [C, G, U | C | A | G] => Arg,
            [A, G, A | G] => Arg,

            // Asparagine
            [A, A, U | C] => Asn,

            // Aspartic acid
            [G, A, U | C] => Asp,

            // Cysteine
            [U, G, U | C] => Cys,

            // Glutamic acid
            [G, A, A | G] => Glu,

            // Glutamine
            [C, A, A | G] => Gln,

            // Glycine
            [G, G, U | C | A | G] => Gly,

            // Histidine
            [C, A, U | C] => His,

            // Isoleucine
            [A, U, U | C | A] => Ile,

            // Leucine
            [U, U, A | G] => Leu,
            [C, U, U | C | A | G] => Leu,

            // Lysine
            [A, A, A | G] => Lys,

            // Methionine [START]
            [A, U, G] => Met,

            // Phenylalanine
            [U, U, U | C] => Phe,

            // Proline
            [C, C, U | C | A | G] => Pro,

            // Serine
            [U, C, U | C | A | G] => Ser,
            [A, G, U | C] => Ser,

            // Threonine
            [A, C, U | C | A | G] => Thr,

            // Tryptophan
            [U, G, G] => Trp,

            // Tyrosine
            [U, A, U | C] => Tyr,

            // Valine
            [G, U, U | C | A | G] => Val,

            // STOP codons
            [U, A, A | G] => Stp,
            [U, G, A] => Stp,

            _ => panic!("Invalid Codon!"),
        }
    });

    if let Some(acid) = acids.next() {
        print!("{}", acid);
    }
    for acid in acids {
        print!(" {}", acid);
    }
}

fn chop(input: &str) {
    // Parse
    let aminos = input
        .split(' ')
        .map(|s| Amino::from_str(s).expect("Invalid Amino!"));

    // Accumulate Open Reading Frames
    let (orfs, _) = aminos.fold(
        (vec![], None),
        |(mut orfs, mut acc): (_, Option<Vec<Amino>>), amino| {
            acc = match (acc, amino) {
                // End the current ORF
                (Some(mut acc), Amino::Stp) => {
                    acc.push(Amino::Stp);
                    orfs.push(acc);
                    None
                }
                // Add the amino to the current protein being created
                (Some(mut acc), amino) => {
                    acc.push(amino);
                    Some(acc)
                }
                // Start a new ORF
                (None, Amino::Met) => Some(vec![Amino::Met]),
                // Between ORF, discard
                (None, _) => None,
            };

            (orfs, acc)
        },
    );

    for orf in orfs {
        for amino in orf {
            print!("{} ", amino);
        }
        println!();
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
        Commands::Chop => chop(&input),
    };
}
