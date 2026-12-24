fn main(){
// El _ delante de una variable o función es el "comodín de descarte"
// (en patrones y asignaciones): le dice al compilador "este valor no lo voy
// a usar, no crees una ligadura ni lances aviso de variable sin usar"

    fn _tipos(){
        let entero: i32 = 10; // valores positivos y negativos, 32 bits
        let cantidad: u32 = 0; // valores >= 0, 32 bits
        let indice: usize = 0; // valores >= 0 y se adapta a la arquitectura de la CPU (x32 o x64) 

        // u8 viene de:
        // u (unsigned), sin signo, no admite negativos
        // 8bits (1byte)
        let _bytes: u8 = 65;
        // let _bytes: u71 = 65; // <- error, u71 es arbitrario, no reconocido por rust.

        let precio: f64 = 48.5; // decimales 64 bits
        let factor: f32 = 0.21; // decimales 32 bits
        
        let pagado: bool = false; // booleanos
        let moneda: char = '€'; // caracteres Unicode

        let etiqueta: &str = "IVA"; // valores entre ""
        let mut nota: String = String::new(); // valor como String, diferente a &str

        let item: (&str, f64) = ("Cafe", 2.5); // tupla
        let lotes: [i32; 3] = [10,20,30]; // array

        nota.push_str(" - urgente"); // añadir texto como str

        println!("{entero}, {cantidad}, {indice}, {precio}, {factor}, {pagado}, {moneda}, {etiqueta}, {nota}, {:?}, {:?}", item, lotes);
        // {:?} y {:#?} imprime en modo debug (para ver rápido el contenido de tuplas, arrays o structs; {} es para texto normal)
    }

    fn _mutabilidad(){
        
        println!("Ejemplo 1: NO mutable");
        {
            let _x = 20;
            // x = 50; // <- da error
            println!("Valor de _x: {_x}\n");
        }

        println!("Ejemplo2: Mutable");
        {
            let mut _x = 20;
            println!("Valor de _x antes de mutar: {_x}");
            _x = 50;
            println!("Valor de _x despues de mutar: {_x}\n");
        }

        println!("Ejemplo3: No mutable, accede al valor en modo 'solo lectura'");
        {
            let temp = 20;

            let _y = &temp;
            println!("Valor de _y: {_y}\n");
            // temp = 50; // <- da error
            // _y = 50;   // <- pide un valor con "&"
            // _y = &50;   // <- da error
        }

        println!("Ejemplo4: Mutable, puedes cambiar a donde referencia");
        {
            let temp = 20;
            let otro = 50;

            let mut _y = &temp;
            println!("Valor de _y: {_y}");
            // temp = 50; // <- da error
            // _y = 50;   // <- pide un valor con "&"
            _y = &40;
            println!("Valor de _y tras cambiar referencia a &40: {_y}");
            _y = &otro;
            println!("Valor de _y tras cambiar referencia a &otro: {_y}\n");
            // *_y = 60; // <- si intentas cambiar el valor (*), da error
        }

        println!("Ejemplo5: Mutable, no puedes cambiar a donde referencia, pero si su valor");
        {
            let mut temp = 20;

            let _z = &mut temp;
            // _z = &mut 50; // <- da error
            println!("Valor de _z antes de cambiar el valor de 'z' (temp): {_z}");
            *_z = 40;
            // temp = 50;    // <- da error
            println!("Valor de _z despues de cambiar el valor de 'z' (temp): {_z}\n");
        }

        println!("Ejemplo6: Mutable, Y se puede cambiar a donde referencia y el valor del mismo");
        {
            let mut temp = 20;
            let mut otra = 50;

            let mut _z = &mut temp;
            println!("Valor de _z antes de cambiar nada: {_z}");
            *_z = 40;
            println!("Valor de _z al cambiar su valor (temp): {_z}");
            println!("Valor de temp: {temp}");
            _z = &mut otra;
            println!("Valor de _z al cambiar su referencia de 'temp' a 'otra': {_z}");
            let _z = &mut 60;
            println!("Valor de _z al sombrear (sobreescribir) la variable con valor '60' : {_z}\n");
        }

        {
            let temp = 20;
            let _z = &temp;
            println!("Extra: dir={:p}, val={}", _z, *_z)
            // :p da la dirección de memoria a la que apunta la variable y que almacena su valor.
        }
    }

    fn _dif_str_string(){
        // &str se usa cuando el texto es fijo, no variable o se toma prestado de otra variable
        // Es una referencia a una cadena literal, y su contenido no puede ser modificado
        // Aunque si que puede ser modificado el a dónde apunta.
        //
        // String si que se puede modificar su contenido (que no significa explícitamente que sea mutable)
        let saludo: &str = "Hola";
        let mut _saludo2: &str = "Hola";
        let mut otro_saludo: String = "Buenas".to_string();

        // saludo.push_str(" mundo!"); // <- error
        // _saludo2.push_str(" mundo!"); // <- error
        _saludo2 = "Hola Mundo!";

        otro_saludo.push_str(" mundo");
        // En rust las comillas simples '' están reservadas para carácteres de tipo "char"
        // No aceptan otros valores, simplemente es así
        otro_saludo.push('!');
        let trozo = &otro_saludo[0..3];
        let mayus = otro_saludo.to_uppercase();

        println!("{saludo} | {_saludo2} | {otro_saludo} | {trozo} | {mayus}");
    }

    fn _conv_numeros(){

        let bytes: u8 = 65;
        let num: i32 = bytes as i32;

        let entrada = " 123\n";
        // .parse() sirve para convertir tanto str como String a otro tipo de valor
        // El tipo de valor tiene que estar definido
        // Ejemplo:
        //   let numero = entrada.trim().parse().expect("Fallo") // <- error
        //   let numero: i32 = entrada.trim().parse().expect("Fallo") // <- correcto
        //   let numero = entrada.trim().parse::<i32>().expect("Fallo"); <- correcto también
        let numero: i32 = entrada.trim().parse().expect("No era un número");
        // O también valdría:
        // let numero: i32 = entrada.trim().parse().unwrap();
        // .unwrap() comprueba que la operación haya ocurrido correctamente
        // La diferencia es que, si ocurre un error, éste devuelve un error genérico
        let vuelta = numero.to_string();

        println!("{num} | {} | {vuelta}", numero + 1);

    }

    fn _result(){
        let _numero: i32 = "123".parse().expect("Fallo");
        // Aqui .parse() no está devolviendo realmente un i32, sino un Result con la forma:
        // Result<i32, ParseIntError>
        // La parte del i32 se rellena si la operación ha tenido éxito, junto con el valor
        // La parte ParseIntError devuelve el error en caso de que se produzca.
        //
        // Los Result se pueden gestionar de 2 formas:
        // - Con .expect() o .unwrap()
        // - Con match, que permite gestionar ambos valores.

        let resultado1 = "123".parse::<i32>();
        let _numero1 = resultado1.unwrap();

        let resultado2 = "123".parse::<i32>();
        match resultado2 {
            Ok(numero2) => println!("El número es: {numero2}"),
            Err(error) => println!("Ha ocurrido un error: {error}"),
        }
    }

    fn _vectores(){
        let bytes: Vec<u8> = vec![55, 56, 57];
        let numeros: Vec<i32> = vec![10, 20, 30];

        let decimales: Vec<f64> = vec![1.5, 2.5, 3.5];

        let caracteres: Vec<char> = vec!['H', 'o', 'l', 'a'];

        let textos: Vec<String> = vec![
            String::from("Hola"),
            String::from("Mundo")
        ];

        // Se pueden combinar Result con vectores para definir qué valores esperar exactamente
        let resultado: Result<Vec<u8>, String>;

        // Aqui Ok() crea un Result<T, E> explícitamente
        let resultado2: Result<Vec<i32>, String> = Ok(vec![10, 20, 30]);

        // Lo anterior se podría simplificar, si no quieres tener en cuenta los errrores, como:
        let resultado3: Vec<i32> = vec![10, 20, 30];

    }
}