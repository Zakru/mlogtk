use std::fmt;

use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"\s+")]
pub enum Token<'a>{
    Error,

    #[regex(r#""([^\\"]|\\.)*""#)]
    String,

    #[regex(r"[\p{L}_][\p{L}_\d]*")]
    Identifier(&'a str),

    #[token("(")]
    LParen,
    #[token(")")]
    RParen,

    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,

    #[token(",")]
    Comma,

    #[token("void")]
    Void,
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error => write!(f, "<error>"),
            Self::String => write!(f, "<string>"),
            Self::Identifier(s) => write!(f, "{s}"),
            Self::LParen => write!(f, "("),
            Self::RParen => write!(f, ")"),
            Self::LBrace => write!(f, "{{"),
            Self::RBrace => write!(f, "}}"),
            Self::Comma => write!(f, ","),
            Self::Void => write!(f, "void"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn tokenize_identifiers() {
        let mut lex = Token::lexer("this is ä t3st");

        assert_eq!(lex.next(), Some(Ok(Token::Identifier("this"))));
        assert_eq!(lex.span(), 0..4);
        assert_eq!(lex.slice(), "this");

        assert_eq!(lex.next(), Some(Ok(Token::Identifier("is"))));
        assert_eq!(lex.span(), 5..7);
        assert_eq!(lex.slice(), "is");

        assert_eq!(lex.next(), Some(Ok(Token::Identifier("ä"))));
        assert_eq!(lex.span(), 8..10);
        assert_eq!(lex.slice(), "ä");

        assert_eq!(lex.next(), Some(Ok(Token::Identifier("t3st"))));
        assert_eq!(lex.span(), 11..15);
        assert_eq!(lex.slice(), "t3st");

        assert_eq!(lex.next(), None);
    }

    #[test]
    fn tokenize_strings() {
        let mut lex = Token::lexer(r#""" "test" "with \"escapes\" that begin with \\""#);

        assert_eq!(lex.next(), Some(Ok(Token::String)));
        assert_eq!(lex.span(), 0..2);
        assert_eq!(lex.slice(), r#""""#);

        assert_eq!(lex.next(), Some(Ok(Token::String)));
        assert_eq!(lex.span(), 3..9);
        assert_eq!(lex.slice(), r#""test""#);

        assert_eq!(lex.next(), Some(Ok(Token::String)));
        assert_eq!(lex.span(), 10..47);
        assert_eq!(lex.slice(), r#""with \"escapes\" that begin with \\""#);

        assert_eq!(lex.next(), None);
    }

    #[test]
    fn tokenize_nonsense() {
        let mut lex = Token::lexer("#");

        assert_matches!(lex.next(), Some(Err(_)));

        assert_eq!(lex.next(), None);
    }
}
