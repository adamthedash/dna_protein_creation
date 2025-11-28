use crate::Nucleotide;

/// Implements a basic spliceosome which removes GU..AG introns
/// This covers ~98.7% of human splice sites
pub struct Spliceosome<I: Iterator<Item = Nucleotide>> {
    inner: I,
    buffer: Vec<Nucleotide>,
}

impl<I: Iterator<Item = Nucleotide>> Spliceosome<I> {
    pub fn new(iter: I) -> Self {
        Self {
            inner: iter,
            buffer: Vec::with_capacity(2),
        }
    }

    /// Try to fill up the internal buffer with 2 items
    fn fill_buffer(&mut self) {
        while self.buffer.len() < 2
            && let Some(item) = self.inner.next()
        {
            self.buffer.push(item);
        }
    }

    /// Consume the iterator until we reach the end of an intron
    fn consume_intron(&mut self) {
        assert!(
            matches!(self.buffer[..], [G, U]),
            "This should only be called at the start of an intron sequence"
        );

        // Advance the iterator until we hit AG
        use Nucleotide::*;
        while !matches!(self.buffer[..], [A, G]) {
            assert!(
                self.buffer.len() == 2,
                "Intron should never appear at the end of a sequence"
            );
            self.buffer.remove(0);
            self.fill_buffer();
        }

        // Remove final AG
        self.buffer.clear();
        self.fill_buffer();
    }
}

impl<I: Iterator<Item = Nucleotide>> Iterator for Spliceosome<I> {
    type Item = Nucleotide;

    fn next(&mut self) -> Option<Self::Item> {
        use Nucleotide::*;

        self.fill_buffer();

        // Check if we're at the start of an intron, and if so, consume it
        while matches!(self.buffer[..], [G, U]) {
            self.consume_intron();
        }

        // We should now be either on an exon, or at the end of the sequence
        if !self.buffer.is_empty() {
            Some(self.buffer.remove(0))
        } else {
            None
        }
    }
}

pub trait Splice: Iterator<Item = Nucleotide> + Sized {
    /// Process this pre-mrna sequence with a spliceozome
    fn splice(self) -> Spliceosome<Self> {
        Spliceosome::new(self)
    }
}
impl<I: Iterator<Item = Nucleotide>> Splice for I {}

#[cfg(test)]
mod tests {
    use crate::{Nucleotide, spliceosome::Splice};

    /// Helper
    fn splice(pre_mrna: &str) -> String {
        let parsed = pre_mrna.chars().map(Nucleotide::from);
        let spliced = parsed.splice();

        spliced.map(char::from).collect::<String>()
    }

    #[test]
    fn test_single_intron() {
        let pre_mrna = "ACGUACUUGAGGA";
        let spliced = splice(pre_mrna);

        assert_eq!(spliced, "ACGA");
    }

    #[test]
    fn test_multiple_introns() {
        let pre_mrna = "AUGGUAAGAGUUACUAGCC";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "AUGACC");
    }

    #[test]
    fn test_no_introns() {
        let pre_mrna = "AUGCUGAAA";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "AUGCUGAAA");
    }

    #[test]
    fn test_intron_at_start() {
        let pre_mrna = "GUAAGUCGA";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "UCGA");
    }

    #[test]
    fn test_intron_at_end() {
        let pre_mrna = "ACGUGUAAG";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "AC");
    }

    #[test]
    fn test_consecutive_introns() {
        let pre_mrna = "AUGGUAAGGUACGUUAGAA";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "AUGAA");
    }

    #[test]
    fn test_empty_sequence() {
        let pre_mrna = "";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "");
    }

    #[test]
    fn test_only_intron() {
        let pre_mrna = "GUAAG";
        let spliced = splice(pre_mrna);
        assert_eq!(spliced, "");
    }
}
