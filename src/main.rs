use calc_language::modules::lexer::tokenize;
use calc_language::modules::parser::parse;
use calc_language::modules::analyzer;
use std::fs;
use calc_language::utils::build::{compile_ir, compile_runtime, link_objects};
use calc_language::modules::builder::{build};
/**
 * 1. Tokenize the Code
 * 2. Parse tokens to AST
 * 3. Run Semantic Analysis
 * 4. Build LLVM IR
 * 5. Optimize IR
 * 6. IR -> Object Code
 * 7. Link -> Executable
 */

fn main() {
    // let reader: BufReader<fs::File> = BufReader::new(fs::File::open("index.sm").unwrap() );

    let s = fs::read_to_string("index.sm").unwrap();
    let tokens = tokenize(&s);
    let f_tokens = format!("{:?}", &tokens);
    fs::write("output/index.tokens", f_tokens).unwrap();

    println!("{:?}", s);
    println!("{tokens:?}");

    match parse(&tokens) {
        Ok(ast) => {
            fs::write("ouput/index.ast.json", ast.to_json()).unwrap();
            let llvm_ir = build(&ast);
            fs::write("output/index.ll", &llvm_ir).unwrap();
            let compiled_index = compile_ir(&llvm_ir).unwrap();
            let compiled_runtime = compile_runtime("src/runtime.c").unwrap();
            link_objects(vec![compiled_index, compiled_runtime], "index");

        }
        Err(e) => eprintln!("parse error: {e}"),
    }
}

/*
fn main() {
    let context = Context::create();
    let module = context.create_module("index");
    let builder = context.create_builder();

    let i64_type = context.i64_type();

    // Signature: fn(i64) -> i64    (false = not variadic)
    let fn_type = i64_type.fn_type(&[i64_type.into()], false);
    let function = module.add_function("double", fn_type, None);

    // Entry block — the builder MUST be positioned before any build_* call
    let entry = context.append_basic_block(function, "entry");
    builder.position_at_end(entry);

    // Grab the incoming argument
    let x = function.get_nth_param(0).unwrap().into_int_value();

    // Constant 2 (the `false` is the sign-extend flag, irrelevant for a literal)
    let two = i64_type.const_int(2, false);

    // x * 2
    let doubled = builder.build_int_mul(x, two, "doubled").unwrap();

    // return
    builder.build_return(Some(&doubled)).unwrap();

    // ---- build `main` -> i32 ----
    let i32_type = context.i32_type();
    let main_type = i32_type.fn_type(&[], false);
    let main_fn = module.add_function("main", main_type, None);

    let main_entry = context.append_basic_block(main_fn, "entry");
    builder.position_at_end(main_entry); // reposition the same builder

    // call double(21)
    let arg = i64_type.const_int(21, false);

    let call = builder
        .build_call(function, &[arg.into()], "calltmp")
        .unwrap();

    let result_i64 = call.try_as_basic_value().unwrap_basic().into_int_value();

    // main returns i32, double returns i64 -> truncate
    let result_i32 = builder
        .build_int_truncate(result_i64, i32_type, "trunc")
        .unwrap();

    builder.build_return(Some(&result_i32)).unwrap();

    // Print the generated IR to stderr so you can see it
    module.print_to_stderr();
    let out: &str = "output/index";

    match compile_ir(&module.to_string(), out) {
        Ok(true) => println!("built ./{out}"),
        Ok(false) => eprintln!("clang failed (see linker error above)"),
        Err(e) => eprintln!("couldn't run clang: {e}"),
    }

} */
