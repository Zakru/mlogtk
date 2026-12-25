use super::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    /// `noop` instruction, a.k.a. "Invalid"
    Noop,

    // Control flow

    /// `wait`
    Wait {
        time: Expression,
    },
    /// `stop` instruction
    Stop,
    /// `end` instruction
    End,
    /// `jump` instruction
    Jump {
        target: i32,
        condition: JumpCondition,
        a: Expression,
        b: Expression,
    },

    // Operations

    /// `set` instruction
    Set {
        variable: Expression,
        value: Expression,
    },
    /// `op` instruction
    Operation {
        result: Expression,
        operation: Operation,
        operand1: Expression,
        operand2: Expression,
    },
    /// `select` instruction
    Select {
        result: Expression,
        condition: JumpCondition,
        operand1: Expression,
        operand2: Expression,
        a: Expression,
        b: Expression,
    },
    /// `lookup` instruction
    Lookup {
        result: Expression,
        table: LookupTable,
        index: Expression,
    },
    /// `packcolor` instruction
    PackColor {
        result: Expression,
        r: Expression,
        g: Expression,
        b: Expression,
        a: Expression,
    },

    // Building control

    /// `sensor` instruction
    Sensor {
        result: Expression,
        building: Expression,
        property: Expression,
    },
    /// `control` instruction
    Control {
        property: Property,
        building: Expression,
        value: Expression,
    },
    /// `radar` instruction
    Radar {
        building: Expression,
        target_types: [TargetType; 3],
        sort: TargetSort,
        order: Expression,
        result: Expression,
    },
    /// `printflush` instruction
    PrintFlush {
        building: Expression,
    },
    /// `drawflush` instruction
    DrawFlush {
        building: Expression,
    },
    /// `getlink` instruction
    GetLink {
        result: Expression,
        index: Expression,
    },

    // Unit control

    /// `ubind` instruction
    UnitBind {
        target: Expression,
    },
    /// `ucontrol` instruction
    UnitControl {
        command: UnitCommand,
        argument1: Expression,
        argument2: Expression,
        argument3: Expression,
    },
    /// `uradar` instruction
    UnitRadar {
        target_types: [TargetType; 3],
        order: Expression,
        sort: TargetSort,
        result: Expression,
    },
    /// `ulocate` instruction
    UnitLocate {
        block_type: BlockType,
        building_type: BuildingType,
        is_enemy: Expression,
        result_x: Expression,
        result_y: Expression,
        result_found: Expression,
        result_building: Expression,
    },

    // Input/output

    /// `read` instruction
    Read {
        result: Expression,
        building: Expression,
        position: Expression,
    },
    /// `write` instruction
    Write {
        building: Expression,
        position: Expression,
        value: Expression,
    },
    /// `draw` instruction
    Draw {
        // TODO
    },
    /// `print`
    Print {
        message: Expression,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Builtin(Builtin),
    Literal(Value),
    Identifier(String),
}

pub fn ident(i: &str) -> Expression {
    Expression::Identifier(i.into())
}

pub fn string(s: &str) -> Expression {
    Expression::Literal(Value::String(s.to_owned().into()))
}

pub fn number(n: f64) -> Expression {
    Expression::Literal(Value::Number(n))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Builtin {}

// TODO
#[derive(Clone, Debug, PartialEq)]
pub enum Property {}

impl<T> From<T> for Expression
where
    T: Into<Value>
{
    fn from(value: T) -> Self {
        Self::Literal(value.into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JumpCondition {
    Equal,
    NotEqual,
    LessThan,
    LessThanEq,
    GreaterThan,
    GreaterThanEq,
    StrictEqual,
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operation {
    /// Addition
    Add,
    /// Subtraction
    Sub,
    /// Multiplication
    Mul,
    /// Division
    Div,
    /// Integer division
    IDiv,
    /// Modulo
    Mod,
    /// Euclidean modulo
    EMod,
    /// Raise to power
    Pow,
    /// Equal -> 1
    Equal,
    /// !=
    NotEqual,
    /// Logical and
    Land,
    /// <
    LessThan,
    /// <=
    LessThanEq,
    /// >
    GreaterThan,
    /// >=
    GreaterThanEq,
    /// Strict equality without type conversion
    StrictEqual,
    /// <<
    Shl,
    /// >>
    Shr,
    /// >>>
    Ushr,
    /// Bitwise or
    Or,
    /// Bitwise and
    And,
    /// Bitwise xor
    Xor,
    /// Bitwise not
    Not,
    /// Max
    Max,
    /// Min
    Min,
    /// Vector angle
    Angle,
    /// Absolute angle difference
    AngleDiff,
    /// Vector length
    Len,
    /// Continuous 2D noise
    Noise,
    /// Absolute value
    Abs,
    /// Sign
    Sign,
    /// Natural logarithm
    Log,
    /// Logarithm
    LogN,
    /// Logarithm base 10
    Log10,
    /// Floor
    Floor,
    /// Ceil
    Ceil,
    /// Round
    Round,
    /// Square root
    Sqrt,
    /// Random value in range [0, arg)
    Rand,
    /// Sine
    Sin,
    /// Cosine
    Cos,
    /// Tangent
    Tan,
    /// Asin
    Asin,
    /// Acos
    Acos,
    /// Atan
    Atan,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LookupTable {
    Unit,
    Item,
    Liquid,
    Building,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TargetType {
    Any,
    Enemy,
    Ally,
    Player,
    Attacker,
    Flying,
    Boss,
    Ground,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TargetSort {
    Distance,
    Health,
    Shield,
    Armor,
    MaxHealth,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnitCommand {
    Idle,
    Stop,
    Move(/* TODO */),
    Approach(/* TODO */),
    Boost(/* TODO */),
    Target(/* TODO */),
    Targetp(/* TODO */),
    ItemDrop(/* TODO */),
    ItemTake(/* TODO */),
    PayDrop(/* TODO */),
    PayTake(/* TODO */),
    PayEnter(/* TODO */),
    Mine(/* TODO */),
    Flag(/* TODO */),
    Build(/* TODO */),
    GetBlock(/* TODO */),
    Within(/* TODO */),
    Unbind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BlockType {
    Ore,
    Building,
    Spawn,
    Damaged,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BuildingType {
    Core,
    Storage,
    Generator,
    Turret,
    Factory,
    Repair,
    Battery,
    Reactor,
}
