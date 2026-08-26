// Sempre que chamarmos esse ! significa que estamos chamando uma macro, não uma função normal.

/*
existem várias macros relacionadas à formatação:
println!
print!
format!
write!
writeln!
*/

/*
{} -> usa Display
{:?} -> Usa Debug
*/

pub fn formatted() {
    let x: i32 = 12;
    println!("{:b}", x); //Binário
    println!("{:o}", x); //Hexadecimal
    println!("{:x}", x); //Octal

    println!("{:5}", x); // Definindo largura mínima de 5 caracteres
    println!("{:<5}", x); //Alinhando à direção, Isso é muito útil quando queremos criar saída tabular.

    println!("{:0>5}", x); // Preenchendo com caracteres os espaçõs vazios

    let pi = 3.141592;

    println!("{:.2}", pi); // Casas decimais

    let nome = "João";

    let mensagem = format!("Olá, {}!", nome); //Formata e retorna uma String.
    println!("{}", mensagem)

    /*
                        FORMATAÇÃO
                           │
             ┌─────────────┼─────────────┐
             │             │             │
            {}            {:?}          {:#?}
             │             │             │
         Display         Debug       Debug bonito
             │             │             │
             ↓             ↓             ↓
        apresentação    debugging    debugging
         amigável        técnico       legível


    println! → imprime
    print!   → imprime sem newline
    format!  → retorna String
    write!   → escreve em um Formatter
    */
}

pub fn exercise() {
    use std::fmt::{self, Display, Formatter};

    struct City {
        name: &'static str,
        // Latitude
        lat: f32,
        // Longitude
        lon: f32,
    }

    impl Display for City {
        // `f` is a buffer, and this method must write the formatted string into it.
        fn fmt(&self, f: &mut Formatter) -> fmt::Result {
            let lat_c = if self.lat >= 0.0 { 'N' } else { 'S' };
            let lon_c = if self.lon >= 0.0 { 'E' } else { 'W' };

            // `write!` is like `format!`, but it will write the formatted string
            // into a buffer (the first argument).
            write!(
                f,
                "{}: {:.3}°{} {:.3}°{}",
                self.name,
                self.lat.abs(),
                lat_c,
                self.lon.abs(),
                lon_c
            )
        }
    }

    #[derive(Debug)]
    struct Color {
        red: u8,
        green: u8,
        blue: u8,
    }

    impl Display for Color {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let red: u32 = self.red.into();
            let green: u32 = self.green.into();
            let blue: u32 = self.blue.into();

            let rgb: u32 = (red * 65_536) + (green * 256) + blue;

            let hex: String = format!("0x{:06X}", rgb);

            write!(f, "RGB({},{},{}, {})", self.red, self.green, self.blue, hex)
        }
    }

    for city in [
        City {
            name: "Dublin",
            lat: 53.347778,
            lon: -6.259722,
        },
        City {
            name: "Oslo",
            lat: 59.95,
            lon: 10.75,
        },
        City {
            name: "Vancouver",
            lat: 49.25,
            lon: -123.1,
        },
    ] {
        println!("{}", city);
    }
    for color in [
        Color {
            red: 128,
            green: 255,
            blue: 90,
        },
        Color {
            red: 0,
            green: 3,
            blue: 254,
        },
        Color {
            red: 0,
            green: 0,
            blue: 0,
        },
    ] {
        // Switch this to use {} once you've added an implementation
        // for fmt::Display.
        println!("{}", color);
    }
}
