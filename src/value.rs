#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    BOOL(bool),
    NIL,
    NUMBER(f32),
}

impl Value {
    pub fn as_number(&self) -> Option<f32> {
        match self {
            Self::NUMBER(x) => Some(*x),
            _ => None,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Value::BOOL(b) => b.to_string(),
            Value::NIL => "nil".into(),
            Value::NUMBER(n) => n.to_string(),
        }
    }

    pub fn is_falsey(&self) -> bool {
        matches!(self, Value::NIL | Value::BOOL(false))
    }
}

// pub type Value = f32;
