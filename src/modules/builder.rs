use crate::types::ast::Ast;
use crate::types::nodes::expr::Expr::{self, Ident};
use crate::types::nodes::stmt::Stmt::{self, VariableDeclaration};
use crate::types::operation::OperationType;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::IntType;
use inkwell::values::{
    BasicMetadataValueEnum, BasicValue, BasicValueEnum, IntValue, PointerValue, ValueKind,
};
use std::collections::{HashMap};

pub fn build(ast: &Ast) -> String {
    let context = Context::create();
    let module =context.create_module("index");
    let mut builder = Builder::new(
        ast,
        &context,
        context.i64_type(),
        context.create_builder(),
        module,
        HashMap::new(),
    );

    let module = builder.build_programm();

    return module.to_string();
}

#[derive(derive_new::new)]
struct Builder<'a, 'ctx> {
    ast: &'a Ast,
    context: &'ctx Context,
    i64_type: IntType<'ctx>,
    builder: inkwell::builder::Builder<'ctx>,
    module: Module<'ctx>,
    variables: HashMap<String, PointerValue<'ctx>>,
}

/**
*  {
     "_type": "VariableDeclaration",
     "name": "z",
     "body": {
       "_type": "Binary",
       "op": "Addition",
       "left": {
         "_type": "Ident",
         "name": "x"
       },
       "right": {
         "_type": "Ident",
         "name": "y"
       }
     }
   }
*/
impl<'a, 'ctx> Builder<'a, 'ctx> {
    fn build_expr(&mut self, expr: &Expr) -> Option<BasicValueEnum<'ctx>> {
        match expr {
            Expr::Num { value } => Some(
                self.i64_type
                    .const_int(*value as u64, false)
                    .as_basic_value_enum(),
            ),
            Expr::Binary { left, right, op } => {
                let lhs = self.build_expr(left).unwrap().into_int_value();
                let rhs = self.build_expr(right).unwrap().into_int_value();
                use OperationType::*;
                Some(match op {
                    Addition => self
                        .builder
                        .build_int_add(lhs, rhs, "addtmp")
                        .unwrap()
                        .as_basic_value_enum(),
                    Subtraction => self
                        .builder
                        .build_int_sub(lhs, rhs, "subtmp")
                        .unwrap()
                        .as_basic_value_enum(),
                    Division => self
                        .builder
                        .build_int_unsigned_div(lhs, rhs, "divtmp")
                        .unwrap()
                        .as_basic_value_enum(),
                    Multiplication => self
                        .builder
                        .build_int_mul(lhs, rhs, "multmp")
                        .unwrap()
                        .as_basic_value_enum(),
                })
            }
            Expr::Ident { name } => {
                let ptr = self.variables[name];
                Some(self.builder.build_load(self.i64_type, ptr, name).unwrap())
            }
            Expr::Call { callee, args } => {
                let function = self.module.get_function(callee).unwrap();
                let llvm_args = args
                    .iter()
                    .map(|arg| self.build_expr(arg).unwrap().into())
                    .collect::<Vec<BasicMetadataValueEnum<'ctx>>>();
                let call = self
                    .builder
                    .build_call(function, &llvm_args, "calltmp")
                    .unwrap();
                match call.try_as_basic_value() {
                    ValueKind::Basic(value) => Some(value),
                    _ => None,
                }
            }
        }
    }

    fn build_stmt(&mut self, stmt: &Stmt) {
        use Stmt::*;
        match stmt {
            VariableDeclaration { name, body } => {
                let value = self.build_expr(body).unwrap().into_int_value();

                // SAFETY: value's lifetime is tied to 'ctx (the context), not to &mut self.
                // The borrow checker can't see this, so we reborrow through a raw pointer.
                let value = unsafe { std::mem::transmute::<IntValue<'_>, IntValue<'ctx>>(value) };
                let builder = &self.builder;

                let ptr = builder
                    .build_alloca(self.i64_type, name)
                    .expect("expected to build alloca");

                let _ = builder.build_store(ptr, value);
                self.variables.insert(name.clone(), ptr);
            },
            Expression { expr }=> {
                self.build_expr(expr);
            }
        }
    }

    fn build_programm(&mut self) -> &Module<'ctx> {
        self.declare_runtime(&self.module);

        let i64_type: IntType<'_> = self.context.i64_type();

        let fn_type = i64_type.fn_type(&[], false);
        let function = &self.module.add_function("main", fn_type, None);

        let entry = self.context.append_basic_block(*function, "entry");

        self.builder.position_at_end(entry);

        for node in self.ast.body.iter() {
            self.build_stmt(node);
        }

        self.builder
            .build_return(Some(&self.i64_type.const_int(0, false)))
            .unwrap();

        return &self.module;
    }

    fn declare_runtime(&self, module: &Module<'ctx>) {
        let void_type = self.context.void_type();

        let print_type = void_type.fn_type(&[self.i64_type.into()], false);

        module.add_function("print", print_type, None);
    }
}