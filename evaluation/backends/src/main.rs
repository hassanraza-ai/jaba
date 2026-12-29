//! Experimental, deliberately narrow compiler. Reject anything except a
//! single straight-line i64 function with two arguments. No CLI integration.
use cranelift_codegen::{
    ir::{AbiParam, InstBuilder, MemFlags, types::*},
    settings::{self, Configurable},
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use jaba_ir::{INT, Inst, Lit, Op, Program};
use std::{collections::HashMap, fmt::Write as _, fs, path::Path, time::Instant};

#[derive(Clone, Copy)]
enum Node {
    Arg,
    Literal(i64),
    Binary(&'static str, usize, usize),
}
struct Kernel {
    values: Vec<Node>,
    result: usize,
}

fn lower(pr: &Program) -> Option<Kernel> {
    if pr.bodies.len() != 2 || pr.entry.is_some() {
        return None;
    }
    let body = &pr.bodies[0];
    if body.params.len() != 2 || body.regs.iter().any(|&id| pr.types[id] != INT) {
        return None;
    }
    let mut values = vec![Node::Arg, Node::Arg];
    let mut slots: HashMap<_, _> = body.params.iter().copied().zip(0..).collect();
    for (_, inst) in &body.code {
        match inst {
            Inst::Drop(id) => {
                slots.remove(id);
            }
            Inst::Set(id, Op::Read(src, _)) => {
                slots.insert(*id, *slots.get(src)?);
            }
            Inst::Set(id, op) => {
                let node = match op {
                    Op::Literal(Lit::Int(n)) => Node::Literal(*n),
                    Op::Binary(sign @ ("+" | "-" | "*"), x, y) => {
                        Node::Binary(sign, *slots.get(x)?, *slots.get(y)?)
                    }
                    _ => return None,
                };
                slots.insert(*id, values.len());
                values.push(node)
            }
            Inst::Return(id) => {
                return Some(Kernel {
                    values,
                    result: *slots.get(id)?,
                });
            }
            _ => return None,
        }
    }
    None
}

impl Kernel {
    fn text(&self, llvm: bool) -> String {
        let mut s = if llvm {
            String::from("define i32 @kernel(i64 %v0,i64 %v1,ptr %out){\nentry:\n")
        } else {
            String::from("#include <stdint.h>\nint kernel(int64_t v0,int64_t v1,int64_t *out){\n")
        };
        for (i, node) in self.values.iter().enumerate() {
            match *node {
                Node::Arg => {}
                Node::Literal(n) => {
                    if llvm {
                        writeln!(s, "%v{i}=add i64 0,{n}").unwrap()
                    } else if n == i64::MIN {
                        writeln!(s, "int64_t v{i}=INT64_MIN;").unwrap()
                    } else {
                        writeln!(s, "int64_t v{i}={n}LL;").unwrap()
                    }
                }
                Node::Binary(sign, a, b) => {
                    let op = match sign {
                        "+" => "add",
                        "-" => "sub",
                        _ => "mul",
                    };
                    if llvm {
                        writeln!(s,"%r{i}=call {{i64,i1}} @llvm.s{op}.with.overflow.i64(i64 %v{a},i64 %v{b})
%v{i}=extractvalue {{i64,i1}} %r{i},0
%err{i}=extractvalue {{i64,i1}} %r{i},1
br i1 %err{i}, label %fault, label %ok{i}
ok{i}:").unwrap();
                    } else {
                        writeln!(
                            s,
                            "int64_t v{i}; if(__builtin_{op}_overflow(v{a},v{b},&v{i}))return 5001;"
                        )
                        .unwrap()
                    }
                }
            }
        }
        if llvm {
            writeln!(
                s,
                "store i64 %v{},ptr %out,align 8\nret i32 0\nfault:\nret i32 5001\n}}",
                self.result
            )
            .unwrap();
            for op in ["add", "sub", "mul"] {
                writeln!(
                    s,
                    "declare {{i64,i1}} @llvm.s{op}.with.overflow.i64(i64,i64)"
                )
                .unwrap();
            }
        } else {
            writeln!(s, "*out=v{};return 0;}}", self.result).unwrap()
        }
        s
    }
    fn clif(&self) -> Vec<u8> {
        let mut flags = settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(settings::Flags::new(flags))
            .unwrap();
        let mut module =
            ObjectModule::new(ObjectBuilder::new(isa, "study", default_libcall_names()).unwrap());
        let mut ctx = module.make_context();
        let sig = &mut ctx.func.signature;
        let pointer = module.target_config().pointer_type();
        sig.params.extend([I64, I64, pointer].map(AbiParam::new));
        sig.returns.push(AbiParam::new(I32));
        let id = module
            .declare_function("kernel", Linkage::Export, sig)
            .unwrap();
        let mut fbc = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let entry = b.create_block();
        let fault = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let mut values = b.block_params(entry)[..2].to_vec();
        let dest = b.block_params(entry)[2];
        for node in &self.values {
            let v = match *node {
                Node::Arg => continue,
                Node::Literal(n) => b.ins().iconst(I64, n),
                Node::Binary(op, x, y) => {
                    let (a, c) = (values[x], values[y]);
                    let (result, overflow) = match op {
                        "+" => b.ins().sadd_overflow(a, c),
                        "-" => b.ins().ssub_overflow(a, c),
                        _ => b.ins().smul_overflow(a, c),
                    };
                    let next = b.create_block();
                    b.ins().brif(overflow, fault, &[], next, &[]);
                    b.switch_to_block(next);
                    result
                }
            };
            values.push(v)
        }
        b.ins().store(MemFlags::new(), values[self.result], dest, 0);
        let zero = b.ins().iconst(I32, 0);
        b.ins().return_(&[zero]);
        b.switch_to_block(fault);
        let code = b.ins().iconst(I32, 5001);
        b.ins().return_(&[code]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(id, &mut ctx).unwrap();
        module.finish().emit().unwrap()
    }
}
fn main() -> Result<(), String> {
    let args = std::env::args().collect::<Vec<_>>();
    let [_, mode, source, path] = args.as_slice() else {
        return Err("c|llvm|clif source output".into());
    };
    let src = fs::read_to_string(source).map_err(|e| e.to_string())?;
    let now = Instant::now();
    let ir = jaba_source::scan(&src)
        .and_then(|(t, _)| jaba_syntax::parse(t))
        .and_then(|ast| jaba_check::check_all(&ast))
        .map_err(|ds| ds[0].render(source, &src, "normal"))?;
    let f = lower(&ir).ok_or("unsupported IR")?;
    let front = now.elapsed();
    let start = Instant::now();
    let data = match mode.as_str() {
        "c" => f.text(false).into_bytes(),
        "llvm" => f.text(true).into_bytes(),
        "clif" => f.clif(),
        _ => return Err("mode".into()),
    };
    println!("{} {}", front.as_nanos(), start.elapsed().as_nanos());
    fs::write(Path::new(path), data).map_err(|e| e.to_string())
}
