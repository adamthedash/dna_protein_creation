#[derive(Debug)]
pub enum Amino {
    A, // Alanine
    R, // Arginine
    N, // Asparagine
    D, // Aspartic acid
    C, // Cysteine
    E, // Glutamic acid
    Q, // Glutamine
    G, // Glycine
    H, // Histidine
    I, // Isoleucine
    L, // Leucine
    K, // Lysine
    M, // Methionine (Start)
    F, // Phenylalanine
    P, // Proline
    S, // Serine
    T, // Threonine
    W, // Tryptophan
    Y, // Tyrosine
    V, // Valine
    X, // Stop
}

impl From<char> for Amino {
    fn from(value: char) -> Self {
        use Amino::*;
        match value {
            'A' => A,
            'R' => R,
            'N' => N,
            'D' => D,
            'C' => C,
            'E' => E,
            'Q' => Q,
            'G' => G,
            'H' => H,
            'I' => I,
            'L' => L,
            'K' => K,
            'M' => M,
            'F' => F,
            'P' => P,
            'S' => S,
            'T' => T,
            'W' => W,
            'Y' => Y,
            'V' => V,
            'X' => X,
            _ => panic!("Invalid Amino Acid Letter: {:?}", value),
        }
    }
}

impl From<Amino> for char {
    fn from(val: Amino) -> Self {
        use Amino::*;
        match val {
            A => 'A',
            R => 'R',
            N => 'N',
            D => 'D',
            C => 'C',
            E => 'E',
            Q => 'Q',
            G => 'G',
            H => 'H',
            I => 'I',
            L => 'L',
            K => 'K',
            M => 'M',
            F => 'F',
            P => 'P',
            S => 'S',
            T => 'T',
            W => 'W',
            Y => 'Y',
            V => 'V',
            X => 'X',
        }
    }
}
