fn main(){
// El _ delante de una variable o función es el "comodín de descarte"
// (en patrones y asignaciones): le dice al compilador "este valor no lo voy
// a usar, no crees una ligadura ni lances aviso de variable sin usar"

    fn _tipos(){
        let entero: i32 = 10; // valores positivos y negativos, 32 bits
        let cantidad: u32 = 0; // valores >= 0, 32 bits
        let indice: usize = 0; // valores >= 0 y se adapta a la arquitectura de la CPU (x32 o x64) 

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

    _mutabilidad();
}