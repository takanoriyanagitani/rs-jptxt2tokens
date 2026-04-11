use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;

use lindera::token::Token;

use lindera::dictionary::Dictionary;

use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

pub fn tokens2writer<W>(tokens: &[Token], wtr: &mut W) -> Result<(), io::Error>
where
    W: Write,
{
    for tok in tokens {
        let surface: &str = &tok.surface;
        writeln!(wtr, "{surface}")?;
    }
    wtr.flush()
}

pub struct Tokenizer(pub lindera::tokenizer::Tokenizer);

impl Tokenizer {
    pub fn text2tokens2writer<W>(&self, txt: &str, wtr: &mut W) -> Result<(), io::Error>
    where
        W: Write,
    {
        let tokens: Vec<Token> = self.0.tokenize(txt).map_err(io::Error::other)?;
        tokens2writer(&tokens, wtr)
    }
}

impl Tokenizer {
    pub fn lines2tokens2writer<I, W>(&self, lines: I, wtr: &mut W) -> Result<(), io::Error>
    where
        I: Iterator<Item = Result<String, io::Error>>,
        W: Write,
    {
        for rline in lines {
            let line: String = rline?;
            self.text2tokens2writer(&line, wtr)?;
        }
        wtr.flush()
    }
}

impl Tokenizer {
    pub fn stdin2tokens2stdout(&self) -> Result<(), io::Error> {
        let o = io::stdout();
        let mut ol = o.lock();
        self.lines2tokens2writer(io::stdin().lock().lines(), &mut BufWriter::new(&mut ol))?;
        ol.flush()
    }
}

impl Tokenizer {
    pub fn new_default() -> Result<Self, io::Error> {
        let dict: Dictionary =
            lindera::dictionary::load_dictionary("embedded://ipadic").map_err(io::Error::other)?;
        let segmenter: Segmenter = Segmenter::new(Mode::Normal, dict, None);
        Ok(Self(lindera::tokenizer::Tokenizer::new(segmenter)))
    }
}

pub fn stdin2tokens2stdout_default() -> Result<(), io::Error> {
    let tok: Tokenizer = Tokenizer::new_default()?;
    tok.stdin2tokens2stdout()
}
