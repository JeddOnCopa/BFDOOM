use bfsdl::{ballistic_config::Config, ballistic_lab::compare};

fn main() {
    let file = std::env::args_os().nth(1).expect("ballistics.toml");
    let config = Config::parse(&std::fs::read_to_string(file).unwrap()).unwrap();
    println!("{config:?}");
    for distance in [512, 1024, 4096] {
        for ads in [false, true] {
            let reports = compare(config, distance, 60, ads);
            for (name, report) in ["Estrato", "MP5"].into_iter().zip(reports) {
                println!("{distance} ads={ads} {name}: {report:?}");
            }
        }
    }
}
