pub mod parse;
pub mod token;

#[cfg(test)]
mod tests {
    use chumsky::{input::Stream, prelude::Parser};
    use logos::Logos;

    use super::{parse::{Function, ReturnType, parser}, token::Token};

    #[test]
    fn main_func() {
        let source = "
        void main() {}
        ";

        let tokens = Token::lexer(source).map(|token| match token {
            Ok(token) => token,
            Err(()) => Token::Error,
        });
        let tokens = Stream::from_iter(tokens);

        assert_eq!(parser().parse(tokens).into_result(), Ok(vec![Function {
            return_type: ReturnType::Void,
            identifier: "main".into(),
            parameters: vec![],
            body: vec![],
        }]))
        // let tokens = Token::lexer("")
        //     .spanned()
        //     .map(|(token, span)| match token {
        //         Ok(token) => (token, span.into()),
        //         Err(()) => (Token::Error, span.into()),
        //     });

        // let tokens = Stream::from_iter(tokens)
        //     .map(source.len()..source.len(), f)

        // match parser().parse(tokens).into_result() {

        // }
    }
}
