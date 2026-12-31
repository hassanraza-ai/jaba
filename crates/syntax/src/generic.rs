use super::*;

#[derive(Clone, Debug)]
pub struct TypeParam {
    pub p: usize,
    pub name: String,
    pub bound: Option<String>,
    pub uses: Vec<usize>,
}
#[derive(Clone, Debug)]
pub struct Trait {
    pub p: usize,
    pub name: String,
    pub methods: Vec<Function>,
}
#[derive(Clone, Debug)]
pub struct Implementation {
    pub p: usize,
    pub contract: String,
    pub target: String,
    pub methods: Vec<Function>,
}

/// Internal head of a function type. Parentheses cannot occur in a user name.
/// The final argument is always the result, including for a zero-argument call.
pub const CALLABLE: &str = "کار()";

/// Type applications are interned by spelling until generic parameters
/// can be substituted. The internal separator cannot appear in a name.
#[derive(Clone, Debug)]
pub struct TypeApplication {
    pub p: usize,
    pub name: String,
    pub args: Vec<String>,
}
impl TypeApplication {
    pub fn key(&self) -> Res<String> {
        if self.args.iter().map(|s| s.len() + 1).sum::<usize>() + self.name.len() > 8192 {
            return Err(err(self.p, 4012, "د عمومي قسم جوړښت ډېر لوے دے"));
        }
        Ok(format!("@{}![{}]", self.name, self.args.join(",")))
    }
}

impl Parser {
    pub(super) fn type_params(&mut self) -> Res<Vec<TypeParam>> {
        let mut generics = vec![];
        if self.eat("[") {
            loop {
                let p = self.p();
                let name = self.name()?;
                let bound = if self.eat(":") {
                    Some(self.name()?)
                } else {
                    None
                };
                self.type_sites.insert(name.clone(), vec![]);
                generics.push(TypeParam {
                    p,
                    name,
                    bound,
                    uses: vec![],
                });
                if self.eat("]") {
                    break;
                }
                self.need(",")?;
            }
        }
        Ok(generics)
    }

    pub(super) fn type_arguments(&mut self) -> Res<Vec<String>> {
        self.guard()?;
        let mut types = vec![];
        loop {
            types.push(self.ty()?);
            if self.eat("]") {
                break;
            }
            self.need(",")?;
        }
        self.depth -= 1;
        Ok(types)
    }

    // An index produces a value. A bracket followed by a call selects
    // concrete types, including nested arrays and outcome types.
    pub(super) fn type_call(&self) -> bool {
        let mut depth = 0;
        for (i, t) in self.tokens.iter().enumerate().skip(self.i) {
            match t.s.as_str() {
                "[" => depth += 1,
                "]" => {
                    depth -= 1;
                    if depth == 0 {
                        return self.tokens.get(i + 1).is_some_and(|t| t.s == "(");
                    }
                }
                "<nl>" | "<end>" => break,
                _ => {}
            }
        }
        false
    }

    pub(super) fn trait_item(&mut self, prog: &mut Program) -> Res<()> {
        let signature = self.take() == "خاصيت";
        let p = self.p();
        let name = self.name()?;
        let target = if signature {
            None
        } else {
            self.need("د")?;
            Some(self.name()?)
        };
        self.need("<nl>")?;
        self.need("<in>")?;
        let mut methods = vec![];
        while !self.eat("<out>") {
            let f = self.function(signature)?;
            if !f.params.first().is_some_and(|a| {
                a.name == "خپل" && !a.owns && a.ty.is_none() && a.default.is_none()
            }) {
                return Err(err(f.p, 111, "د کار اول قيمت «خپل» وليکه"));
            }
            if !f.generics.is_empty()
                || f.params
                    .iter()
                    .skip(1)
                    .any(|a| a.ty.is_none() || a.default.is_some())
                || f.result.is_none()
            {
                return Err(err(
                    f.p,
                    112,
                    "د خاصيت په کار کښې د قيمتونو او نتيجې قسمونه وليکه",
                )
                .hint("کار_وکړه نوم(خپل) -> ليک"));
            }
            methods.push(f)
        }
        if let Some(target) = target {
            prog.implementations.push(Implementation {
                p,
                contract: name,
                target,
                methods,
            })
        } else {
            prog.traits.push(Trait { p, name, methods })
        }
        Ok(())
    }
}
