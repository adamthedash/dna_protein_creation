A small utility for translating DNA sequences to proteins.  

Usage:  
```bash
# Create mRNA from DNA
cat data/c_elegens_dna.txt | cargo run transcribe > data/c_elegens_pre_mrna.txt

# Splice introns from mRNA (eukaryotes only)
cat data/c_elegens_pre_mrna.txt | cargo run splice > data/c_elegens_mrna.txt

# Create Amino Acids from mRNA
cat data/c_elegens_mrna.txt | cargo run translate > data/c_elegens_aminos.txt

# Chop into Open Reading Frames (Potential proteins)
cat data/c_elegens_aminos.txt | cargo run chop > data/c_elegens_orfs.txt
```

Example data is [C-Elegens Chromosome I](https://ftp.ensembl.org/pub/release-115/fasta/caenorhabditis_elegans/dna/)  
```bash
# Download data
mkdir data && curl https://ftp.ensembl.org/pub/release-115/fasta/caenorhabditis_elegans/dna/Caenorhabditis_elegans.WBcel235.dna.chromosome.I.fa.gz | gzip -d -c > data/c_elegens_raw.fa

# Isolate DNA string
tail -n +2 data/c_elegens_raw.fa | tr -d '\n' > data/c_elegens_dna.txt
```

