use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use xsd_parser::{
    config::{Config, RendererConfig, Schema},
    exec_generator, exec_interpreter, exec_optimizer, exec_parser, exec_render, generate,
    models::{code::Module, data::DataTypes, meta::MetaTypes, schema::Schemas},
};

pub fn generate_test<P1, P2>(input_xsd: P1, expected_rs: P2, mut config: Config)
where
    P1: AsRef<Path>,
    P2: AsRef<Path>,
{
    let input_xsd = input_xsd.as_ref().canonicalize().unwrap();
    let expected_rs = expected_rs.as_ref();

    // For debugging purposes enable the following lines
    // let cargo_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    // let target_dir = std::env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "../target".into());
    // let target_dir = Path::new(&target_dir);
    // let relative_xsd = input_xsd.strip_prefix(cargo_dir).unwrap();
    // let debug_dir = target_dir
    //     .join("logs")
    //     .join(relative_xsd)
    //     .join(expected_rs.file_name().unwrap());
    // std::fs::create_dir_all(&debug_dir).unwrap();

    // config.parser.debug_output = Some(debug_dir.join("schemas.log"));
    // config.interpreter.debug_output = Some(debug_dir.join("interpreter.log"));
    // config.optimizer.debug_output = Some(debug_dir.join("optimizer.log"));

    config.parser.schemas.push(Schema::File(input_xsd));

    let actual = generate(config).unwrap();
    let actual = actual.to_string();

    generate_test_validate(actual, expected_rs);
}

pub fn render_with_customizations(
    input_xsd: impl AsRef<Path>,
    config: Config,
    customize_meta: impl FnOnce(&Schemas, &mut MetaTypes),
    customize_data: impl FnOnce(&mut DataTypes<'_>),
) -> Module {
    with_generated_data(input_xsd, config, customize_meta, |data, renderer| {
        customize_data(data);
        exec_render(renderer, data).unwrap()
    })
}

pub fn with_generated_data<R>(
    input_xsd: impl AsRef<Path>,
    mut config: Config,
    customize_meta: impl FnOnce(&Schemas, &mut MetaTypes),
    use_data: impl FnOnce(&mut DataTypes<'_>, RendererConfig) -> R,
) -> R {
    config
        .parser
        .schemas
        .push(Schema::File(input_xsd.as_ref().canonicalize().unwrap()));
    let schemas = exec_parser(config.parser).unwrap();
    let mut meta = exec_interpreter(config.interpreter, &schemas).unwrap();
    customize_meta(&schemas, &mut meta);
    let meta = exec_optimizer(config.optimizer, meta).unwrap();
    let mut data = exec_generator(config.generator, &schemas, &meta).unwrap();
    use_data(&mut data, config.renderer)
}

pub fn generate_test_no_input<P>(expected_rs: P, config: Config)
where
    P: AsRef<Path>,
{
    let actual = generate(config).unwrap();
    let actual = actual.to_string();

    generate_test_validate(actual, expected_rs);
}

pub fn generate_test_validate<P1, P2>(actual: P1, expected_rs: P2)
where
    P1: AsRef<str>,
    P2: AsRef<Path>,
{
    let actual = actual.as_ref();
    let actual = fmt_code(actual);

    #[cfg(not(feature = "update-expectations"))]
    {
        use std::fs::read_to_string;

        use text_diff::print_diff;

        let expected = read_to_string(expected_rs).unwrap();
        let expected = fmt_code(&expected);

        if expected != actual {
            println!("=== expected:\n{expected}");
            println!("=== actual:\n{actual}");
            println!("=== diff:\n");

            print_diff(&expected, &actual, "\n");

            panic!("Code does not match!");
        }
    }

    #[cfg(feature = "update-expectations")]
    {
        std::fs::write(expected_rs, actual).unwrap();
    }
}

fn fmt_code(s: &str) -> String {
    fn exec(s: &str) -> String {
        let mut child = Command::new("rustfmt")
            .args(["--emit", "stdout"])
            .args(["--edition", "2021"])
            .args(["--config", "normalize_doc_attributes=true"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn rustfmt: {}", e))
            .expect("Unable to spawn rustfmt command");

        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(s.as_bytes())
            .expect("Unable to write data to stdin");
        let output = child
            .wait_with_output()
            .expect("Unable to get formatted output");

        #[cfg(not(feature = "update-expectations"))]
        if !output.status.success() {
            panic!(
                "rustfmt failed with status {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )
        }

        #[cfg(feature = "update-expectations")]
        if !output.status.success() {
            return s.into();
        }

        String::from_utf8(output.stdout).expect("Invalid output")
    }

    // double format because rustfmt does not always format the same code the
    // same way, especially when it comes to trailing newlines. By running it
    // twice we can ensure that the output is consistent.
    exec(&exec(s))
}
