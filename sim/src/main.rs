use sim::{asm::parse::parse_from_str, environment::Environment, processor::Processor};

fn main() {
    println!("This program has yet to be developed. Only a demo program will be executed.");

    let mut env = Environment::new();
    env.insert_building("cell1".into(), Box::new([0.; 64]));
    let program = parse_from_str(r#"
        set i 0
        write i cell1 i
        op add i i 1
        jump 1 always 0 0
    "#).expect("failed to parse");

    println!("{program:?}");

    let mut processor = Processor::new();

    loop {
        processor.tick(&program, &mut env);
        println!("{:?}", (0..64).into_iter().filter_map(|i| env.get_building("cell1").map(|b| b.read(i)).flatten()).collect::<Vec<_>>());
        #[allow(deprecated)]
        std::thread::sleep_ms(500);
    }
}