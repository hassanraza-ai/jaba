//! Token-level recursive descent. AST positions are byte offsets into the input.
use jaba_source::{Error, Res, Token, canonical, err, ident};
mod data;
mod generic;
pub use data::*;
pub use generic::*;
type Name = String;
pub type Args = Vec<(Option<Name>, E)>;
#[derive(Debug, Clone)]
pub struct E(pub usize, pub X);
#[derive(Debug, Clone)]
pub enum X {
    Num(i64),
    Decimal(i64),
    Bool(bool),
    Char(char),
    Text(String),
    Name(Name),
    Array(Vec<E>),
    Tuple(Vec<E>),
    Format(Vec<E>),
    Call(Name, Args),
    Specialize(Name, Vec<String>, Args),
    Member(Box<E>, Name, Option<Args>),
    Index(Box<E>, Box<E>),
    Unary(&'static str, Box<E>),
    Binary(&'static str, Box<E>, Box<E>),
}
#[derive(Debug, Clone)]
pub struct S(pub usize, pub St);
#[derive(Debug, Clone)]
pub enum Pattern {
    Name(usize, Name),
    Tuple(usize, Vec<Pattern>),
}
impl Pattern {
    fn parse(E(p, expr): E) -> Res<Self> {
        match expr {
            X::Name(n) => Ok(Self::Name(p, n)),
            X::Tuple(v) => Ok(Self::Tuple(
                p,
                v.into_iter().map(Self::parse).collect::<Res<_>>()?,
            )),
            _ => Err(err(p, 113, "د قوسونو دننه يوازې نومونه وليکه")),
        }
    }
}
pub type Block = Vec<S>;
#[derive(Debug, Clone)]
pub enum St {
    Bind(Name, String, Option<String>, E),
    Unpack(Pattern, E),
    Expr(E),
    Ret(Option<E>),
    Break,
    Continue,
    If(E, Block, Block),
    Match(E, Vec<Arm>),
    While(E, Block),
    For(Name, E, Block),
    Range(E, E, Block),
    Lock(Name, E, Block),
}
#[derive(Debug, Clone)]
pub struct Param {
    pub owns: bool,
    pub p: usize,
    pub name: Name,
    pub ty: Option<Name>,
    pub default: Option<E>,
}
#[derive(Debug, Clone)]
pub struct Function {
    pub generics: Vec<TypeParam>,
    pub p: usize,
    pub name: Name,
    pub public: bool,
    pub doc: String,
    pub params: Vec<Param>,
    pub result: Option<Name>,
    pub body: Block,
}
#[derive(Debug, Default, Clone)]
pub struct Program {
    pub foreign: Vec<jaba_catalog::Foreign>,
    /// First global byte of each source file, in load order.
    pub source_starts: Vec<usize>,
    /// Expression offset to the corresponding named argument label.
    pub argument_labels: std::collections::BTreeMap<usize, usize>,
    pub traits: Vec<Trait>,
    pub implementations: Vec<Implementation>,
    pub funcs: Vec<Function>,
    pub defs: Vec<Definition>,
    pub applications: std::collections::BTreeMap<String, TypeApplication>,
    pub top: Block,
}
fn name(s: &str) -> bool {
    ident(s)&&!"که نو ګنې او يا نه بدلېدونکی ټاکلے کار_وکړه ښکاره پټ واپس ودرېږه دوام د تر منفي رښتيا دروغ سم ناسم صحيح غلط".split_whitespace().any(|w|s==w)
}
struct Parser {
    tokens: Vec<Token>,
    i: usize,
    depth: usize,
    faults: Vec<Error>,
    type_sites: std::collections::BTreeMap<String, Vec<usize>>,
    argument_labels: std::collections::BTreeMap<usize, usize>,
    wrappers: std::collections::BTreeMap<String, Definition>,
    applications: std::collections::BTreeMap<String, TypeApplication>,
}
pub fn parse(tokens: Vec<Token>) -> Result<Program, Vec<Error>> {
    let mut a = Parser {
        tokens,
        i: 0,
        depth: 0,
        faults: vec![],
        type_sites: Default::default(),
        argument_labels: Default::default(),
        wrappers: Default::default(),
        applications: Default::default(),
    };
    let mut prog = Program::default();
    while a.s() != "<end>" && a.faults.len() < 21 {
        let start = a.i;
        let item = if matches!(a.s(), "جوړ_کړه" | "انتخاب") && name(a.next())
            || matches!(a.s(), "ښکاره" | "پټ") && matches!(a.next(), "جوړ_کړه" | "انتخاب")
        {
            a.definition(&mut prog)
        } else if matches!(a.s(), "خاصيت" | "عملي_کړه") && name(a.next()) {
            a.trait_item(&mut prog)
        } else if matches!(a.s(), "کار_وکړه" | "ښکاره" | "پټ") {
            a.function(false).map(|v| prog.funcs.push(v))
        } else {
            a.stmt().map(|v| prog.top.push(v))
        };
        if let Err(e) = item {
            a.faults.push(e);
            a.depth = 0;
            if start == a.i {
                a.take();
            }
            while !matches!(a.s(), "<end>" | "<nl>") {
                a.take();
            }
            a.eat("<nl>");
            while a.eat("<out>") {}
        }
    }
    if a.faults.is_empty() {
        prog.applications = a.applications;
        prog.argument_labels = a.argument_labels;
        prog.defs.extend(a.wrappers.into_values());
        Ok(prog)
    } else {
        Err(a.faults)
    }
}
impl Parser {
    fn t(&self) -> &Token {
        &self.tokens[self.i]
    }
    fn s(&self) -> &str {
        &self.t().s
    }
    fn p(&self) -> usize {
        self.t().p
    }
    fn next(&self) -> &str {
        self.tokens.get(self.i + 1).map_or("", |x| x.s.as_str())
    }
    fn take(&mut self) -> String {
        let x = self.s().to_owned();
        if x != "<end>" {
            self.i += 1
        }
        x
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.s() == s {
            self.take();
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Res<()> {
        if self.eat(s) {
            Ok(())
        } else {
            let what = match s {
                "<nl>" => "د کرښې ختم",
                "<in>" => "څلور خالي ځايونه",
                "<out>" => "د بلاک ختم",
                _ => s,
            };
            Err(err(self.p(), 101, format!("دلته «{what}» پکار دے"))
                .hint(format!("«{what}» ورزيات کړه")))
        }
    }
    fn name(&mut self) -> Res<Name> {
        if name(self.s()) {
            Ok(self.take())
        } else {
            Err(err(self.p(), 102, "دلته نوم پکار دے"))
        }
    }
    fn assign(&mut self) -> Res<bool> {
        if self.eat("برابر") {
            self.need("کړه")?;
            Ok(true)
        } else {
            Ok(self.eat("="))
        }
    }
    fn ty(&mut self) -> Res<String> {
        let p = self.p();
        let s = self.take();
        match s.as_str() {
            "پوره" => {
                self.need("شمېره")?;
                Ok("int".into())
            }
            "اعشاري" => {
                self.need("شمېره")?;
                Ok("decimal".into())
            }
            "تالا" => Ok("lock".into()),
            "چينل" => Ok("channel".into()),
            "قاموس" if self.s() != "[" => Ok("dictionary".into()),
            "ليک" => Ok("text".into()),
            "حرف" => Ok("char".into()),
            "هو_نه" => Ok("bool".into()),
            "تش" => Ok("unit".into()),
            "کار" if self.eat("(") => {
                self.guard()?;
                let mut args = vec![];
                if !self.eat(")") {
                    loop {
                        let value = self.ty()?;
                        if value == "unit" {
                            return Err(err(p, 2005, "تش يوازې د کار د نتيجې دپاره دے"));
                        }
                        args.push(value);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?;
                    }
                }
                self.need("->")?;
                args.push(self.ty()?);
                self.depth -= 1;
                let app = TypeApplication {
                    p,
                    name: CALLABLE.into(),
                    args,
                };
                let key = app.key()?;
                self.applications.entry(key.clone()).or_insert(app);
                Ok(key)
            }
            "نتيجه" | "امکان" if self.eat("[") => {
                self.guard()?;
                let ok = self.ty()?;
                let error = if s == "نتيجه" {
                    Some(if self.eat(",") {
                        self.ty()?
                    } else {
                        "text".into()
                    })
                } else {
                    None
                };
                self.need("]")?;
                self.depth -= 1;
                let d = Definition::outcome(p, ok, error);
                let code = format!("@{}", d.name);
                self.wrappers.entry(d.name.clone()).or_insert(d);
                Ok(code)
            }
            "(" => {
                self.guard()?;
                let mut types = vec![self.ty()?];
                self.need(",")?;
                loop {
                    types.push(self.ty()?);
                    if self.eat(")") {
                        break;
                    }
                    self.need(",")?;
                }
                self.depth -= 1;
                let d = Definition::tuple(p, types)?;
                let code = format!("@{}", d.name);
                self.wrappers.entry(d.name.clone()).or_insert(d);
                Ok(code)
            }
            "لړۍ" => {
                self.need("[")?;
                self.guard()?;
                let t = self.ty()?;
                self.depth -= 1;
                if t == "unit" {
                    return Err(err(p, 2005, "تش يوازې د کار د نتيجې دپاره دے"));
                }
                self.need("]")?;
                Ok(format!("[{t}]"))
            }
            _ if name(&s) => {
                if let Some(uses) = self.type_sites.get_mut(&s) {
                    uses.push(p)
                }
                if self.eat("[") {
                    let args = self.type_arguments()?;
                    let application = TypeApplication { p, name: s, args };
                    let key = application.key()?;
                    self.applications.entry(key.clone()).or_insert(application);
                    return Ok(key);
                }
                Ok(format!("@{s}"))
            }
            _ => Err(err(p, 2001, format!("ناپېژندلے قسم «{s}»"))),
        }
    }
    fn ann(&mut self, sep: &str) -> Res<Option<String>> {
        if self.eat(sep) {
            let p = self.p();
            let ty = self.ty()?;
            if ty == "unit" && sep != "->" {
                return Err(err(p, 2005, "تش يوازې د کار د نتيجې دپاره دے"));
            }
            Ok(Some(ty))
        } else {
            Ok(None)
        }
    }
    fn function(&mut self, signature: bool) -> Res<Function> {
        let doc = self.t().doc.clone();
        let public = self.eat("ښکاره");
        if !public {
            self.eat("پټ");
        }
        self.need("کار_وکړه")?;
        let p = self.p();
        let name = self.name()?;
        let mut generics = self.type_params()?;
        self.need("(")?;
        let mut params = vec![];
        if !self.eat(")") {
            loop {
                let p = self.p();
                let owns = self.s() == "مالک" && crate::name(self.next());
                if owns {
                    self.take();
                }
                let name = self.name()?;
                let ty = self.ann(":")?;
                let default = if self.assign()? {
                    Some(self.expr()?)
                } else {
                    None
                };
                params.push(Param {
                    owns,
                    p,
                    name,
                    ty,
                    default,
                });
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        let result = self.ann("->")?;
        let body = if signature {
            self.need("<nl>")?;
            vec![]
        } else {
            self.suite()?
        };
        for param in &mut generics {
            param.uses = self.type_sites.remove(&param.name).unwrap_or_default();
        }
        Ok(Function {
            generics,
            p,
            name,
            public,
            doc,
            params,
            result,
            body,
        })
    }
    fn guard(&mut self) -> Res<()> {
        self.depth += 1;
        if self.depth > 256 {
            Err(err(self.p(), 103, "عبارت ډېر ژور دے"))
        } else {
            Ok(())
        }
    }
    fn suite(&mut self) -> Res<Block> {
        self.need("<nl>")?;
        self.need("<in>")?;
        self.guard()?;
        let mut v = vec![];
        while !self.eat("<out>") {
            v.push(self.stmt()?);
        }
        self.depth -= 1;
        Ok(v)
    }
    fn conditional(&mut self) -> Res<St> {
        self.guard()?;
        let test = self.expr()?;
        self.need("نو")?;
        let yes = self.suite()?;
        let no = if self.eat("ګنې") {
            if self.eat("که") {
                vec![S(self.p(), self.conditional()?)]
            } else {
                self.suite()?
            }
        } else {
            vec![]
        };
        self.depth -= 1;
        Ok(St::If(test, yes, no))
    }
    fn stmt(&mut self) -> Res<S> {
        let p = self.p();
        let a = if self.s() == "وګوره" && !matches!(self.next(), "=" | ":" | "برابر") {
            self.take();
            self.matching()?
        } else if self.eat("تالا_کړه") {
            self.need("(")?;
            let lock = self.expr()?;
            self.need(")")?;
            self.need("په_نوم")?;
            let name = self.name()?;
            St::Lock(name, lock, self.suite()?)
        } else if self.eat("که") {
            self.conditional()?
        } else if self.eat("تر") {
            self.need("څو")?;
            St::While(self.expr()?, self.suite()?)
        } else if self.eat("د") {
            if self.eat("هر") {
                let n = self.name()?;
                self.need("په")?;
                let e = self.expr()?;
                self.need("کښې")?;
                St::For(n, e, self.suite()?)
            } else {
                let lo = self.bin(4)?;
                self.need("نه")?;
                self.need("تر")?;
                let hi = self.bin(4)?;
                self.need("پورې")?;
                St::Range(lo, hi, self.suite()?)
            }
        } else {
            let a = if self.eat("واپس") {
                self.need("ورکړه")?;
                St::Ret(if self.s() == "<nl>" {
                    None
                } else {
                    Some(self.expr()?)
                })
            } else if self.eat("ودرېږه") {
                St::Break
            } else if self.eat("دوام") {
                self.need("ورکړه")?;
                St::Continue
            } else if matches!(self.s(), "بدلېدونکی" | "ټاکلے")
                || (name(self.s()) && matches!(self.next(), ":" | "=" | "برابر"))
            {
                let kind = if matches!(self.s(), "بدلېدونکی" | "ټاکلے") {
                    self.take()
                } else {
                    String::new()
                };
                let n = self.name()?;
                let ty = self.ann(":")?;
                if !self.assign()? {
                    return Err(err(self.p(), 104, "دلته = يا برابر کړه پکار دي"));
                }
                St::Bind(n, kind, ty, self.expr()?)
            } else if matches!(
                self.s(),
                "راوړه" | "جوړ_کړه" | "انتخاب" | "وګوره" | "خاصيت" | "عملي_کړه"
            ) {
                return Err(err(p, 4000, "دا ځانګړنه په دې نسخه کښې نشته"));
            } else {
                let expr = self.expr()?;
                if matches!(expr.1, X::Tuple(_)) && self.assign()? {
                    St::Unpack(Pattern::parse(expr)?, self.expr()?)
                } else {
                    St::Expr(expr)
                }
            };
            self.need("<nl>")?;
            a
        };
        Ok(S(p, a))
    }
    fn expr(&mut self) -> Res<E> {
        self.bin(1)
    }
    fn bin(&mut self, min: u8) -> Res<E> {
        self.guard()?;
        let p = self.p();
        let mut a = if min <= 3 && self.eat("نه") {
            E(p, X::Unary("!", Box::new(self.bin(3)?)))
        } else if self.eat("-") || self.eat("منفي") {
            if self.s().contains('.')
                && jaba_decimal::magnitude(self.s()) == Ok(1 << 63)
                && !matches!(self.next(), "**" | "طاقت")
            {
                self.take();
                E(p, X::Decimal(i64::MIN))
            } else if self.s() == "9223372036854775808" && !matches!(self.next(), "**" | "طاقت")
            {
                self.take();
                E(p, X::Num(i64::MIN))
            } else {
                E(p, X::Unary("-", Box::new(self.bin(6)?)))
            }
        } else {
            self.atom()?
        };
        let mut compared = false;
        let mut chain = 0;
        loop {
            let p = self.p();
            let (level, op) = match self.s() {
                "يا" => (1, "||"),
                "او" => (2, "&&"),
                "==" => (3, "=="),
                "!=" => (3, "!="),
                "<" => (3, "<"),
                ">" => (3, ">"),
                "<=" => (3, "<="),
                ">=" => (3, ">="),
                "د" => (3, "phrase"),
                "+" | "جمع" => (4, "+"),
                "-" | "منفي" => (4, "-"),
                "*" | "ضرب" => (5, "*"),
                "/" | "تقسيم" => (5, "/"),
                "%" | "باقي" => (5, "%"),
                "**" | "طاقت" => (6, "**"),
                s if (name(s) || s.starts_with(|x: char| x.is_ascii_digit()))
                    && self.next() == "يا"
                    && self
                        .tokens
                        .get(self.i + 2)
                        .is_some_and(|t| matches!(t.s.as_str(), "زيات" | "کم")) =>
                {
                    (3, "inclusive")
                }
                _ => break,
            };
            if level < min {
                break;
            }
            chain += 1;
            if chain > 256 {
                return Err(err(p, 103, "عبارت ډېر اوږد دے"));
            }
            if level == 3 && compared {
                return Err(err(p, 105, "د دوو شرطونو په منځ کښې «او» وليکه"));
            }
            compared = level == 3;
            let (op, b) = if op == "inclusive" {
                let b = self.atom()?;
                self.need("يا")?;
                let op = if self.eat("زيات") {
                    ">="
                } else {
                    self.need("کم")?;
                    "<="
                };
                self.need("دے")?;
                (op, b)
            } else {
                self.take();
                let b = self.bin(if level == 6 { 6 } else { level + 1 })?;
                let op = if op == "phrase" {
                    let op = if self.eat("نه") {
                        if self.eat("کم") {
                            "<"
                        } else {
                            self.need("زيات")?;
                            ">"
                        }
                    } else {
                        self.need("سره")?;
                        self.need("برابر")?;
                        if self.eat("نه") { "!=" } else { "==" }
                    };
                    self.need("دے")?;
                    op
                } else {
                    op
                };
                (op, b)
            };
            a = E(p, X::Binary(op, Box::new(a), Box::new(b)))
        }
        self.depth -= 1;
        // Parentheses can join several individually short left-associative
        // chains. Bound the actual tree before later recursive passes.
        if min == 1 || min == 4 {
            let mut nodes = vec![(&a, 0)];
            while let Some((E(pos, x), level)) = nodes.pop() {
                if level > 256 {
                    return Err(err(*pos, 103, "عبارت ډېر ژور دے"));
                }
                let child = level + 1;
                match x {
                    X::Binary(_, a, b) | X::Index(a, b) => {
                        nodes.push((a, child));
                        nodes.push((b, child));
                    }
                    X::Member(base, _, args) => {
                        nodes.push((base, child));
                        if let Some(v) = args {
                            nodes.extend(v.iter().map(|(_, e)| (e, child)))
                        }
                    }
                    X::Unary(_, v) => nodes.push((v, child)),
                    X::Array(v) | X::Tuple(v) | X::Format(v) => {
                        nodes.extend(v.iter().map(|e| (e, child)))
                    }
                    X::Call(_, v) | X::Specialize(_, _, v) => {
                        nodes.extend(v.iter().map(|(_, e)| (e, child)))
                    }
                    _ => {}
                }
            }
        }
        Ok(a)
    }
    fn atom(&mut self) -> Res<E> {
        if matches!(self.s(), "<nl>" | "<end>") {
            return Err(err(self.p(), 110, "قيمت وليکه"));
        }
        let p = self.p();
        let s = self.take();
        let mut a = match s.as_str() {
            "(" => {
                let e = self.expr()?;
                if self.eat(",") {
                    let mut items = vec![e];
                    loop {
                        items.push(self.expr()?);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?;
                    }
                    E(p, X::Tuple(items))
                } else {
                    self.need(")")?;
                    e
                }
            }
            "[" => {
                let mut data = vec![];
                if !self.eat("]") {
                    loop {
                        data.push(self.expr()?);
                        if self.eat("]") {
                            break;
                        }
                        self.need(",")?;
                    }
                }
                E(p, X::Array(data))
            }
            "سم" | "صحيح" | "رښتيا" => E(p, X::Bool(true)),
            "ناسم" | "غلط" | "دروغ" => E(p, X::Bool(false)),
            _ if s.starts_with(['\'', '"']) => literal(p, &s)?,
            _ if s.as_bytes()[0].is_ascii_digit() => {
                if s.contains('.') {
                    let value = jaba_decimal::magnitude(&s).map_err(|e| match e {
                        jaba_decimal::Fault::Precision => {
                            err(p, 2035, "د ټکي نه پس تر شپږو پورې شمېرې وليکه")
                        }
                        _ => err(p, 2002, "شمېره د حد نه زياته ده"),
                    })?;
                    E(
                        p,
                        X::Decimal(
                            i64::try_from(value)
                                .map_err(|_| err(p, 2002, "شمېره د حد نه زياته ده"))?,
                        ),
                    )
                } else {
                    E(
                        p,
                        X::Num(
                            s.parse()
                                .map_err(|_| err(p, 2002, "شمېره د حد نه زياته ده"))?,
                        ),
                    )
                }
            }
            _ if name(&s) => E(p, X::Name(s)),
            _ => return Err(err(p, 106, "دلته يو قيمت يا نوم پکار دے")),
        };
        let mut count = 0;
        while matches!(self.s(), "(" | "[" | ".") {
            count += 1;
            if count > 256 {
                return Err(err(p, 103, "عبارت ډېر ژور دے"));
            }
            if self.eat(".") {
                let pos = self.p();
                let field = self.name()?;
                let args = if self.eat("(") {
                    Some(self.arguments()?)
                } else {
                    None
                };
                a = E(pos, X::Member(Box::new(a), field, args));
                continue;
            }
            if self.s() == "[" && matches!(a.1, X::Name(_)) && self.type_call() {
                let X::Name(n) = a.1 else { unreachable!() };
                self.take();
                let types = self.type_arguments()?;
                self.need("(")?;
                a = E(p, X::Specialize(n, types, self.arguments()?));
                continue;
            }
            if self.eat("[") {
                let i = self.expr()?;
                self.need("]")?;
                a = E(p, X::Index(Box::new(a), Box::new(i)));
                continue;
            }
            self.take();
            let X::Name(n) = a.1 else {
                return Err(err(p, 107, "د کار نوم وليکه"));
            };
            a = E(p, X::Call(n, self.arguments()?))
        }
        Ok(a)
    }
    fn arguments(&mut self) -> Res<Args> {
        let mut args = vec![];
        if !self.eat(")") {
            loop {
                let label = self.p();
                let key = if name(self.s()) && matches!(self.next(), "=" | "برابر") {
                    let k = self.take();
                    self.assign()?;
                    Some(k)
                } else {
                    None
                };
                let value = self.expr()?;
                if key.is_some() {
                    self.argument_labels.insert(value.0, label);
                }
                args.push((key, value));
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        Ok(args)
    }
}
fn literal(p: usize, s: &str) -> Res<E> {
    let ch = s.starts_with('\'');
    let mut cs = s[1..s.len() - 1].char_indices().peekable();
    let mut parts = vec![];
    let mut txt = String::new();
    while let Some((i, x)) = cs.next() {
        let at = p + 1 + i;
        match x {
            '\\' => txt.push(match cs.next().map(|v| v.1) {
                Some('n') => '\n',
                Some('t') => '\t',
                Some(y @ ('"' | '\'' | '\\')) => y,
                _ => return Err(err(at, 108, "ناسمه نښه")),
            }),
            '{' | '}' if !ch => {
                if cs.peek().is_some_and(|v| v.1 == x) {
                    cs.next();
                    txt.push(x);
                    continue;
                }
                if x == '}' {
                    return Err(err(at, 109, "اضافي قوس"));
                }
                let mut n = String::new();
                loop {
                    match cs.next() {
                        Some((_, '}')) => break,
                        Some((_, y)) => n.push(y),
                        None => return Err(err(at, 109, "قوس بند کړه")),
                    }
                }
                if !name(&n) {
                    return Err(err(at + 1, 110, "يوازې نوم وليکه"));
                }
                if !txt.is_empty() {
                    parts.push(E(p, X::Text(std::mem::take(&mut txt))))
                }
                parts.push(E(at + 1, X::Name(canonical(&n))));
            }
            _ => txt.push(x),
        }
    }
    if ch {
        return if txt.chars().count() == 1 {
            Ok(E(p, X::Char(txt.chars().next().unwrap())))
        } else {
            Err(err(p, 111, "يو حرف وليکه"))
        };
    }
    if parts.is_empty() {
        Ok(E(p, X::Text(txt)))
    } else {
        if !txt.is_empty() {
            parts.push(E(p, X::Text(txt)))
        }
        Ok(E(p, X::Format(parts)))
    }
}
