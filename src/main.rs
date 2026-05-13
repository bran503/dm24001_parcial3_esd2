#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}
//  Box<Nodo: Asignar nodos en el *heap* , Rust necesita conocer el tamaño de los tipos
//  en tiempo de compilación. Como `Nodo` contiene otros `Nodo` (recursivo), 
//  su tamaño sería infinito en el stack. `Box` guarda el dato en el heap y solo 
//  almacena un puntero de tamaño conocido.

//  as_ref(): Leer sin tomar ownership | Convierte `&Option<Box<T>>` 
//  en `Option<&Box<T>>`. Nos permite "ver" si hay un valor y acceder a él sin moverlo.
//  Esencial para calcular balances sin violar el borrow checker.


// take(): Extraer valor dejando `None` | Reemplaza el contenido
// de un `Option` con `None` y devuelve el valor original. 
// Vital en rotaciones: nos permite "robar" temporalmente un hijo del padre para 
// reestructurar el árbol sin errores de préstamo mutable.



fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };
    let isbn_nuevo = libro.isbn;

    if isbn_nuevo < nodo.libro.isbn {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        return nodo;
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}

// FASE 2: Búsqueda por referencia

fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    match nodo {
        Some(n) => {
            if isbn == n.libro.isbn { Some(&n.libro) }
            else if isbn < n.libro.isbn { buscar(&n.izquierdo, isbn) }
            else { buscar(&n.derecho, isbn) }
        }
        None => None,
    }
}

// FASE 3: Eliminación con rebalanceo

fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {

        // Caso 1 y 2: Hoja o un solo hijo


        if nodo.izquierdo.is_none() {
            return nodo.derecho;
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo;
        }

        // Caso 3: Dos hijos -> Sucesor in-orden


        let sucesor_libro = {
            let mut actual = nodo.derecho.as_ref().unwrap();
            while let Some(ref izq) = actual.izquierdo {
                actual = izq;
            }
            actual.libro.clone()
        };
        
        //Se guarda el ISBN antes del move

        let isbn_sucesor = sucesor_libro.isbn;
        nodo.libro = sucesor_libro;
        nodo.derecho = eliminar(nodo.derecho.take(), isbn_sucesor);
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Rebalanceo post-eliminación

    if balance > 1 {
        let bal_izq = obtener_balance(nodo.izquierdo.as_ref().unwrap());
        if bal_izq >= 0 {
            return Some(rotar_derecha(nodo));
        } else {
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }

    if balance < -1 {
        let bal_der = obtener_balance(nodo.derecho.as_ref().unwrap());
        if bal_der <= 0 {
            return Some(rotar_izquierda(nodo));
        } else {
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

// FASE 4: Búsqueda por Rango (Opción A)

fn buscar_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> Vec<&Libro> {
    let mut res = Vec::new();
    if let Some(n) = nodo {
        if n.libro.isbn > min { res.extend(buscar_rango(&n.izquierdo, min, max)); }
        if n.libro.isbn >= min && n.libro.isbn <= max { res.push(&n.libro); }
        if n.libro.isbn < max { res.extend(buscar_rango(&n.derecho, min, max)); }
    }
    res
}

fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!("{:indent$}[ISBN:{}] {}", "", n.libro.isbn, n.libro.titulo, indent = nivel * 4);
        imprimir(&n.izquierdo, nivel + 1);
    }
}

fn main() {
    let mut raiz: Option<Box<Nodo>> = None;
    let datos = vec![
        (10, "El Quijote"), (20, "1984"), (30, "Hamlet"),
        (5, "Fahrenheit 451"), (2, "La Odisea"), (25, "El Principito"),
    ];

    println!("--- Inserción Inicial ---");
    for (isbn, titulo) in datos {
        raiz = Some(insertar(raiz.take(), Libro { isbn, titulo: titulo.to_string() }));
    }
    imprimir(&raiz, 0);

    // FASE 2: Prueba de Búsqueda
    println!("\n--- FASE 2: Búsqueda ---");
    match buscar(&raiz, 20) {
        Some(l) => println!("Encontrado: {} (ISBN: {})", l.titulo, l.isbn),
        None => println!("No encontrado"),
    }
    match buscar(&raiz, 99) {
        Some(l) => println!("Encontrado: {}", l.titulo),
        None => println!("Correcto: ISBN 99 no existe en el catálogo."),
    }

    // FASE 3: Prueba de Eliminación

    println!("\n--- FASE 3: Eliminación (Eliminar 20) ---");
    raiz = eliminar(raiz.take(), 20);
    imprimir(&raiz, 0);
    println!("Árbol balanceado tras eliminación.");

    // FASE 4: Búsqueda por Rango

    println!("\n--- FASE 4: Rango [5, 25] ---");
    let rango = buscar_rango(&raiz, 5, 25);
    for libro in rango {
        println!("{} (ISBN: {})", libro.titulo, libro.isbn);
    }
}