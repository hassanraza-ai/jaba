use super::*;

#[derive(Clone, Debug)]
pub struct Definition {
    pub generics: Vec<TypeParam>,
    pub name: Name,
    pub p: usize,
    pub public: bool,
    pub doc: String,
    pub kind: Kind,
}
#[derive(Clone, Debug)]
pub enum Kind {
    Record(Vec<Field>),
    Enum(Vec<Variant>),
}
#[derive(Clone, Debug)]
pub struct Field {
    pub name_at: usize,
    pub name: Name,
    pub ty: String,
    pub p: usize,
    pub public: bool,
}
#[derive(Clone, Debug)]
pub struct Variant {
    pub name: Name,
    pub p: usize,
    pub payload: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct CasePattern {
    pub p: usize,
    pub qualifier: Option<Name>,
    pub case: Name,
    pub items: Vec<Payload>,
}
#[derive(Clone, Debug)]
pub enum Payload {
    Name(usize, Name),
    Tuple(usize, Vec<Payload>),
    Case(CasePattern),
}
#[derive(Clone, Debug)]
pub struct Arm {
    pub pattern: CasePattern,
    pub guard: Option<E>,
    pub body: Block,
}

impl Parser {
    pub(super) fn definition(&mut self, program: &mut Program) -> Res<()> {
        let doc = self.t().doc.clone();
        let public = self.eat("ښکاره");
        if !public {
            self.eat("پټ");
        }
        let is_enum = self.take() == "انتخاب";
        let p = self.p();
        let name = self.name()?;
        let mut generics = self.type_params()?;
        if is_enum && !generics.is_empty() {
            return Err(err(p, 4000, "عمومي قسمونه اوس يوازې په جوړښت کښې کارېږي"));
        }
        self.need("<nl>")?;
        self.need("<in>")?;
        let mut cases = Vec::new();
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        while !self.eat("<out>") {
            let pos = self.p();
            if is_enum {
                let variant = self.name()?;
                let mut payload = Vec::new();
                if self.eat("(") {
                    loop {
                        payload.push(self.ty()?);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?;
                    }
                }
                self.need("<nl>")?;
                cases.push(Variant {
                    name: variant,
                    p: pos,
                    payload,
                });
            } else if self.s() == "کار_وکړه"
                || matches!(self.s(), "ښکاره" | "پټ") && self.next() == "کار_وکړه"
            {
                if !generics.is_empty() {
                    return Err(err(pos, 4000, "د عمومي جوړښت کار جلا وليکه"));
                }
                let mut method = self.function(false)?;
                if !method.generics.is_empty() {
                    return Err(err(pos, 112, "د قسمونو نومونه د خپلواک کار سره وليکه"));
                }
                let receiver = method
                    .params
                    .first_mut()
                    .filter(|x| !x.owns && x.name == "خپل" && x.default.is_none() && x.ty.is_none())
                    .ok_or_else(|| err(pos, 111, "د کار اول قيمت «خپل» وليکه"))?;
                receiver.ty = Some(format!("@{name}"));
                method.name = format!("{name}.{}", method.name);
                methods.push(method);
            } else {
                let public = self.eat("ښکاره");
                if !public {
                    self.eat("پټ");
                }
                let name_at = self.p();
                let field = self.name()?;
                self.need(":")?;
                let ty = self.ty()?;
                self.need("<nl>")?;
                fields.push(Field {
                    name_at,
                    p: pos,
                    name: field,
                    public,
                    ty,
                });
            }
        }
        program.funcs.extend(methods);
        let kind = if is_enum {
            Kind::Enum(cases)
        } else {
            Kind::Record(fields)
        };
        for param in &mut generics {
            param.uses = self.type_sites.remove(&param.name).unwrap_or_default();
        }
        program.defs.push(Definition {
            generics,
            name,
            p,
            public,
            kind,
            doc,
        });
        Ok(())
    }
    pub(super) fn matching(&mut self) -> Res<St> {
        let value = self.expr()?;
        self.need("<nl>")?;
        self.need("<in>")?;
        let mut arms = Vec::new();
        while !self.eat("<out>") {
            let pattern = self.case_pattern()?;
            let guard = if self.eat("که") {
                let test = self.expr()?;
                self.need("نو")?;
                Some(test)
            } else {
                None
            };
            arms.push(Arm {
                pattern,
                guard,
                body: self.suite()?,
            });
        }
        Ok(St::Match(value, arms))
    }

    fn case_pattern(&mut self) -> Res<CasePattern> {
        let p = self.p();
        let first = self.name()?;
        let (qualifier, case) = if self.eat(".") {
            (Some(first), self.name()?)
        } else {
            (None, first)
        };
        let items = if self.eat("(") {
            self.payloads()?
        } else {
            vec![]
        };
        Ok(CasePattern {
            p,
            qualifier,
            case,
            items,
        })
    }

    fn payloads(&mut self) -> Res<Vec<Payload>> {
        self.guard()?;
        let mut items = vec![];
        if !self.eat(")") {
            loop {
                let p = self.p();
                items.push(if self.eat("(") {
                    let fields = self.payloads()?;
                    if fields.len() < 2 {
                        return Err(err(p, 2047, "دوه يا زيات نومونه وليکه"));
                    }
                    Payload::Tuple(p, fields)
                } else if matches!(self.next(), "(" | ".") {
                    Payload::Case(self.case_pattern()?)
                } else {
                    Payload::Name(p, self.name()?)
                });
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        self.depth -= 1;
        Ok(items)
    }
}

impl Definition {
    /// Structural tuples share the existing record layout. Brackets keep
    /// their canonical names distinct from user-defined identifiers.
    pub fn tuple(p: usize, types: Vec<String>) -> Res<Self> {
        if types.len() < 2 || types.iter().any(|t| t == "unit") {
            return Err(err(p, 2047, "په قوسونو کښې دوه يا زيات قيمتونه وليکه"));
        }
        if types.iter().map(|s| s.len() + 1).sum::<usize>() > 8192 {
            return Err(err(p, 4012, "د قسم جوړښت ډېر لوے دے"));
        }
        let name = format!("tuple[{}]", types.join(","));
        Ok(Self::structural(p, name, types))
    }

    /// Internal slots are also used for checking collection dependencies.
    pub fn structural(p: usize, name: String, types: Vec<String>) -> Self {
        let fields = types
            .into_iter()
            .enumerate()
            .map(|(i, ty)| Field {
                p,
                name_at: p,
                name: i.to_string(),
                ty,
                public: false,
            })
            .collect();
        Self {
            p,
            name,
            public: true,
            generics: Vec::new(),
            doc: String::new(),
            kind: Kind::Record(fields),
        }
    }

    pub fn tuple_fields(&self) -> Option<&[Field]> {
        match &self.kind {
            Kind::Record(fields) if self.name.starts_with("tuple[") => Some(fields),
            _ => None,
        }
    }

    /// Canonical shape used by the parser and by inferred library results.
    pub fn outcome(p: usize, ok: String, error: Option<String>) -> Self {
        let (name, a, b) = if let Some(e) = &error {
            (format!("نتيجه[{ok},{e}]"), "کامياب", "غلطي")
        } else {
            (format!("امکان[{ok}]"), "شته", "نشته")
        };
        Self {
            p,
            name,
            public: true,
            generics: Vec::new(),
            doc: String::new(),
            kind: Kind::Enum(vec![
                Variant {
                    p,
                    name: a.into(),
                    payload: vec![ok],
                },
                Variant {
                    p,
                    name: b.into(),
                    payload: error.into_iter().collect(),
                },
            ]),
        }
    }
}
