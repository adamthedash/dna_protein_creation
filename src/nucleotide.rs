/// For both DNA & RNA
#[derive(Clone, Debug)]
pub enum Nucleotide {
    A,
    C,
    G,
    T,
    U,
}

impl From<char> for Nucleotide {
    fn from(value: char) -> Self {
        use Nucleotide::*;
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

impl From<Nucleotide> for char {
    fn from(val: Nucleotide) -> Self {
        use Nucleotide::*;
        match val {
            A => 'A',
            C => 'C',
            G => 'G',
            T => 'T',
            U => 'U',
        }
    }
}
