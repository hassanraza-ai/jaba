//! Pattern matching on borrowed values. Test each enclosing tag before
//! fetching its payload. A failed guard tries the next source arm.
use super::*;
use std::collections::BTreeSet;

// Each disjoint region describes the still-possible tags at the tested
// field paths. Untested fields are unrestricted. Only split paths that
// actually appear in a pattern, never enumerate the whole product type.
#[derive(Clone)]
enum Choices {
    One(usize),
    Except(BTreeSet<usize>),
}
type Region = BTreeMap<Vec<usize>, Choices>;
struct Test {
    path: Vec<usize>,
    tag: usize,
    count: usize,
}
struct Coverage {
    remaining: Vec<Region>,
    previous: Option<usize>,
}
impl Coverage {
    fn new() -> Self {
        Self {
            remaining: vec![Region::new()],
            previous: None,
        }
    }
    fn add(&mut self, arm: &Arm, tests: &[Test], budget: &mut usize) -> Res<()> {
        let p = arm.pattern.p;
        let complex = || err(p, 4013, "د څانګو شمېر ډېر دے").hint("يو بل وګوره وکاروه");
        if let Some(E(at, X::Bool(false))) = arm.guard {
            return Err(err(at, 2028, "دا شرط تل ناسم دے").hint("شرط سم کړه يا دا څانګه لرې کړه"));
        }
        let mut useful = false;
        let mut rest = Vec::new();
        for mut region in std::mem::take(&mut self.remaining) {
            let intersects = tests.iter().all(|t| match region.get(&t.path) {
                Some(Choices::One(i)) => *i == t.tag,
                Some(Choices::Except(excluded)) => !excluded.contains(&t.tag),
                None => true,
            });
            useful |= intersects;
            if !intersects || arm.guard.is_some() {
                rest.push(region);
                continue;
            }
            // Save the part failing each successive test. The last part
            // satisfies every test and is covered by this unguarded arm.
            for t in tests {
                if matches!(region.get(&t.path), Some(Choices::One(_))) {
                    continue;
                }
                let mut excluded = match region.remove(&t.path) {
                    Some(Choices::Except(set)) => set,
                    _ => BTreeSet::new(),
                };
                excluded.insert(t.tag);
                if excluded.len() < t.count {
                    // Bound both the number and size of region copies, including
                    // long sets of excluded variants. Share this limit across arms.
                    let cost = 1
                        + t.path.len()
                        + excluded.len()
                        + region
                            .iter()
                            .map(|(path, c)| {
                                path.len()
                                    + match c {
                                        Choices::One(_) => 1,
                                        Choices::Except(tags) => tags.len(),
                                    }
                            })
                            .sum::<usize>();
                    *budget = budget.checked_sub(cost).ok_or_else(complex)?;
                    if rest.len() >= 4096 {
                        return Err(complex());
                    }
                    let mut failed = region.clone();
                    failed.insert(t.path.clone(), Choices::Except(excluded));
                    rest.push(failed);
                }
                region.insert(t.path.clone(), Choices::One(t.tag));
            }
        }
        if !useful {
            let e = err(p, 2028, format!("«{}» ته وار نه راځي", arm.pattern.case));
            return Err(if let Some(at) = self.previous {
                e.related(at)
            } else {
                e
            });
        }
        if arm.guard.is_none() && rest.is_empty() {
            self.previous = Some(p);
        }
        self.remaining = rest;
        Ok(())
    }
}

fn variant(reg: &data::Registry, ty: Ty, pat: &CasePattern) -> Res<(usize, usize, Vec<Ty>)> {
    let d = reg.definition(pat.p, ty)?;
    let Kind::Enum(cases) = &d.kind else {
        return Err(err(pat.p, 2026, "«وګوره» ته د انتخاب قيمت ورکړه"));
    };
    let invalid = || {
        err(
            pat.p,
            2027,
            format!("«{}» د «{}» برخه نه ده", pat.case, d.name),
        )
        .related(d.p)
    };
    if pat.qualifier.as_deref().is_some_and(|n| n != d.name) {
        return Err(invalid());
    }
    let tag = cases
        .iter()
        .position(|v| v.name == pat.case)
        .ok_or_else(invalid)?;
    let selected = &cases[tag];
    if pat.items.len() != selected.payload.len() {
        return Err(err(
            pat.p,
            2029,
            format!("«{}» ته {} نومونه وليکه", pat.case, selected.payload.len()),
        )
        .related(selected.p));
    }
    let types = selected
        .payload
        .iter()
        .map(|t| reg.resolve(selected.p, t))
        .collect::<Res<_>>()?;
    Ok((tag, cases.len(), types))
}

struct ArmPlan {
    next: usize,
    path: Vec<usize>,
    tests: Vec<Test>,
    bindings: Vec<(usize, String, Id)>,
}
impl Lower<'_, '_> {
    fn check_tag(&mut self, p: usize, which: Id, tag: usize, next: usize) {
        let expected = self.lit(p, Lit::Int(tag as i64));
        let test = self.set(p, BOOL, Op::Binary("==", which, expected));
        self.emit(p, False(test, next));
    }

    fn payloads(
        &mut self,
        base: Id,
        items: &[Payload],
        types: &[Ty],
        plan: &mut ArmPlan,
    ) -> Res<()> {
        for (i, (item, &ty)) in items.iter().zip(types).enumerate() {
            plan.path.push(i);
            match item {
                Payload::Name(p, n) => {
                    let field = self.field(*p, base, i, ty);
                    plan.bindings.push((*p, n.clone(), field));
                }
                Payload::Tuple(p, parts) => {
                    let reg = &self.w.registry;
                    let fields = reg
                        .tuple_fields(ty)
                        .ok_or_else(|| err(*p, 2047, "دلته جوړه پکار ده"))?;
                    if fields.len() != parts.len() {
                        return Err(err(*p, 2048, format!("{} نومونه وليکه", fields.len())));
                    }
                    let types = fields
                        .iter()
                        .map(|f| reg.resolve(*p, &f.ty))
                        .collect::<Res<Vec<_>>>()?;
                    let field = self.field(*p, base, i, ty);
                    self.payloads(field, parts, &types, plan)?;
                }
                Payload::Case(pat) => {
                    let (tag, count, types) = variant(&self.w.registry, ty, pat)?;
                    plan.tests.push(Test {
                        path: plan.path.clone(),
                        tag,
                        count,
                    });
                    let field = self.field(pat.p, base, i, ty);
                    let which = self.set(pat.p, INT, Op::Builtin("tag", vec![field]));
                    self.check_tag(pat.p, which, tag, plan.next);
                    self.payloads(field, &pat.items, &types, plan)?;
                }
            }
            plan.path.pop();
        }
        Ok(())
    }

    pub(super) fn matching(&mut self, p: usize, e: &E, arms: &[Arm]) -> Res<bool> {
        let value = self.expr(e, false)?;
        let ty = self.w.types.domain[value];
        let d = self.w.registry.definition(p, ty)?;
        let Kind::Enum(cases) = &d.kind else {
            return Err(err(p, 2026, "«وګوره» ته د انتخاب قيمت ورکړه"));
        };
        let mut budget = 65536;
        let mut coverage: Vec<_> = cases.iter().map(|_| Coverage::new()).collect();
        let which = self.set(p, INT, Op::Builtin("tag", vec![value]));
        let end = self.label();
        let mut returns = true;
        for arm in arms {
            let pat = &arm.pattern;
            let (tag, _, types) = variant(&self.w.registry, ty, pat)?;
            let next = self.label();
            let start = self.temps.len();
            let mut plan = ArmPlan {
                next,
                path: vec![],
                tests: vec![],
                bindings: vec![],
            };
            self.check_tag(pat.p, which, tag, next);
            self.payloads(value, &pat.items, &types, &mut plan)?;
            coverage[tag].add(arm, &plan.tests, &mut budget)?;
            self.scopes.push(Scope::default());
            for (at, name, field) in plan.bindings {
                self.bind(at, &name, field, false, true)?;
                // A failed pattern leaves the original payload for the next
                // arm. Only a selected arm must handle its bound outcomes.
                if self
                    .w
                    .registry
                    .outcome(self.w.types.domain[field])
                    .is_some()
                {
                    self.w.pattern_failures.insert(field, next);
                }
            }
            if let Some(guard) = &arm.guard {
                let held = self.held.len();
                let condition = self.expr(guard, false)?;
                self.req(condition, BOOL, guard.0)?;
                self.emit(guard.0, False(condition, next));
                self.held.truncate(held);
            }
            returns &= self.block(&arm.body, false)?;
            self.cleanup(self.scopes.len() - 1);
            self.scopes.pop();
            // Failed tests may have initialized only a prefix. All registers
            // start empty, and dropping an empty register is valid.
            let temps = self.temps[start..].to_vec();
            self.flush(start);
            self.emit(pat.p, Jump(end));
            self.emit(pat.p, Label(next));
            for id in temps.into_iter().rev() {
                self.emit(pat.p, Drop(id));
            }
        }
        let missing = coverage
            .iter()
            .zip(cases)
            .filter(|(c, _)| !c.remaining.is_empty())
            .map(|(_, v)| v.name.as_str())
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(
                err(p, 2030, format!("دا برخې پاتې دي — {}", missing.join("، ")))
                    .related(d.p)
                    .hint("په «وګوره» کښې د هرې برخې دپاره بې شرطه څانګه وليکه"),
            );
        }
        self.emit(p, Trap);
        self.emit(p, Label(end));
        Ok(returns)
    }
}
