use chumsky::{input::ValueInput, prelude::*};

use super::token::Token;

#[derive(Debug, PartialEq)]
pub enum ReturnType {
    Void,
    Type(Type),
}

#[derive(Debug, PartialEq)]
pub enum Type {}

#[derive(Debug, PartialEq)]
pub struct Function {
    pub return_type: ReturnType,
    pub identifier: String,
    pub parameters: Vec<Variable>,
    pub body: Vec<Statement>,
}

#[derive(Debug, PartialEq)]
pub struct Variable {
    pub value_type: Type,
    pub identifier: String,
}

#[derive(Debug, PartialEq)]
pub enum Statement {

}

pub fn parser<'t, 'src: 't, I>() -> impl Parser<'t, I, Vec<Function>>
where
    I: ValueInput<'t, Token = Token<'src>, Span = SimpleSpan>,
{
    function_declaration().repeated().collect()
}

fn function_declaration<'t, 'src: 't, I>() -> impl Parser<'t, I, Function>
where
    I: ValueInput<'t, Token = Token<'src>, Span = SimpleSpan>,
{
    let return_type = just(Token::Void).map(|_| ReturnType::Void).or(value_type().map(|t| ReturnType::Type(t)));


    group((
        return_type,
        identifier(),
        variable()
            .separated_by(just(Token::Comma))
            .collect()
            .delimited_by(just(Token::LParen), just(Token::RParen)),
        statement()
            .repeated()
            .collect()
            .delimited_by(just(Token::LBrace), just(Token::RBrace))
    ))
    .map(|(return_type, identifier, parameters, body)| Function {
        return_type,
        identifier,
        parameters,
        body,
    })
}

fn statement<'t, 'src: 't, I>() -> impl Parser<'t, I, Statement>
where
    I: ValueInput<'t, Token = Token<'src>, Span = SimpleSpan>,
{
    empty().filter(|_| false).labelled("statement parsing unimplemented").map(|_| unreachable!())
}

fn variable<'t, 'src: 't, I>() -> impl Parser<'t, I, Variable>
where
    I: ValueInput<'t, Token = Token<'src>, Span = SimpleSpan>,
{
    value_type()
        .then(identifier())
        .map(|(value_type, identifier)| Variable { value_type, identifier })
}

fn identifier<'t, 'src: 't, I>() -> impl Parser<'t, I, String>
where
    I: ValueInput<'t, Token = Token<'src>, Span = SimpleSpan>,
{
    select!{ Token::Identifier(s) => s.to_owned() }
}

fn value_type<'t, 'src: 't, I>() -> impl Parser<'t, I, Type>
where
    I: ValueInput<'t, Token = Token<'src>, Span = SimpleSpan>,
{
    empty().filter(|_| false).labelled("value type parsing unimplemented").map(|_| unreachable!())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_main_func() {
        assert_eq!(parser().parse(&[Token::Void, Token::Identifier("main"), Token::LParen, Token::RParen, Token::LBrace, Token::RBrace]).into_result(), Ok(vec![Function {
            return_type: ReturnType::Void,
            identifier: "main".into(),
            parameters: vec![],
            body: vec![],
        }]));
    }
}
