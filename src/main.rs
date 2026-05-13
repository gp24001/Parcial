#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    // Option permite que un hijo pueda existir (Some) o estar vacío (None).
    //
    // Box guarda el nodo hijo en el heap y permite crear
    // estructuras recursivas como árboles, ya que un Nodo
    // contiene otros Nodos dentro de sí mismo.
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
            // Todo nodo recien creado es una hoja con altura = 1
            altura: 1,
        }
    }
}

// as_ref() permite mirar el contenido del Option sin moverlo ni modificarlo.
// Convierte el Box en una referencia para poder acceder al nodo de forma segura.
//
// map_or retorna 0 si el option esta vacio (None), en caso contrario retorna
// la altura del nodo (Some)
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

// Recalcula la altura de un nodo como 1 + la mayor altura entre sus hijos
fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

// El balance indica qué lado del árbol es más alto
// Positivo  -> izquierda más alta
// Negativo  -> derecha más alta
// Si el balance es mayor a 1 o menor a -1, el árbol necesita rotación.
fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// take() extrae el hijo del Option y deja None.
// Esto permite mover nodos de forma segura durante la rotación sin romper las reglas de ownership.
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

// Inserta un libro en el árbol AVL y devuelve la nueva raíz del subárbol.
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

    // Caso izquierda-izquierda (LL):
    // Se insertó un nodo en la izquierda del hijo izquierdo.
    // Se corrige con rotación derecha.
    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    // Caso derecha-derecha (RR):
    // Se insertó un nodo en la derecha del hijo derecho.
    // Se corrige con rotación izquierda.
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    // Caso izquierda-derecha (LR):
    // Se insertó un nodo en la derecha del hijo izquierdo.
    // Se corrige rotando a la izquierda y luego a la derecha.
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso derecha-izquierda (RL)
    // Se insertó un nodo en la izquierda del hijo derecho.
    // Se coriige rotando a la derecha y luego a la izquierda.
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}

// Imprime el árbol mostrando primero el subárbol derecho, luego el nodo actual y después el izquierdo.
// La indentación representa el nivel del nodo en el árbol.
fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!(
            "{:indent$}[ISBN: {}] {}",
            "",
            n.libro.isbn,
            n.libro.titulo,
            indent = nivel * 4
        );
        imprimir(&n.izquierdo, nivel + 1);
    }
}

// ============================================================
// FASE 1 – .take() en rotaciones
// ============================================================
// // En Rust no se puede mover directamente un campo de un struct
// mientras el struct sigue en uso, porque podría quedar inválido.
// .take() extrae el valor de un Option y deja None en su lugar,
// permitiendo mover subárboles de forma segura.
//
// Esto es necesario en las rotaciones AVL, donde los nodos
// cambian de posición constantemente sin violar las reglas
// de ownership y borrow checker.

// ===================================================================
// FASE 1 – Prueba de escritorio: inserción  de [10, 20, 30, 5, 2, 25]
// ===================================================================
//
// Paso 1 – Insertar 10:
//   10
//
// Paso 2 – Insertar 20:
//    10
//      \
//      20
//
// Paso 3 – Insertar 30:
//   Estado antes del balance:
//     10
//       \
//       20
//         \
//         30
//   Balance en nodo 10: 0 - 2 = -2  --> desbalanceado, caso RR
//   ROTACION IZQUIERDA sobre 10:
//       20
//      /  \
//    10    30
//
// Paso 4 – Insertar 5:
//       20
//      /  \
//    10    30
//   /
//  5
//
// Paso 5 – Insertar 2:
//   Estado antes del balance en nodo 10:
//        20
//       /  \
//     10    30
//    /
//   5
//  /
// 2
//   Balance en nodo 10: 2 - 0 = 2  --> desbalanceado, caso LL
//   ROTACION DERECHA sobre 10:
//       20
//      /  \
//     5    30
//    / \
//   2  10
//
// Paso 6 – Insertar 25:
//   25 va al subárbol derecho de 20, hijo izquierdo de 30.
//   Balance en nodo 30: 1, en nodo 20: 0 → sin rotación.
//
//   Estado final del árbol:
//
//           20
//          /  \
//         5    30
//        / \   /
//       2  10 25
//
// Rotaciones ocurridas:
//   - Al insertar 30: rotación izquierda en nodo 10 (caso RR).
//   - Al insertar  2: rotación derecha en nodo 10 (caso LL).

// ============================================================
//                FASE 2 – Búsqueda por ISBN
// ============================================================

fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    //as_ref() convierte el Option en una referencia, permitiendo acceder al nodo
    // sin moverlo y ? verifica si el Option es None.
    // Si es None, la función retorna None automáticamente.
    // Si es Some, extrae la referencia del nodo.
    let nodo_actual = nodo.as_ref()?;

    if isbn == nodo_actual.libro.isbn {
        // Se encontró el nodo: devuelve la referencia al Libro.
        Some(&nodo_actual.libro)
    } else if isbn < nodo_actual.libro.isbn {
        // El ISBN buscado es menor: se desciende por la izquierda.
        buscar(&nodo_actual.izquierdo, isbn)
    } else {
        // El ISBN buscado es mayor: se desciende por la derecha.
        buscar(&nodo_actual.derecho, isbn)
    }
}

// ============================================================
//                  FASE 3 – Eliminación
// ============================================================

// Busca el nodo con el ISBN más pequeño del subárbol.
// Se usa como sucesor in-order al eliminar un nodo con dos hijos.
fn encontrar_minimo(nodo: &Nodo) -> &Nodo {
    match &nodo.izquierdo {
        Some(hijo) => encontrar_minimo(hijo),
        None => nodo,
    }
}

// Rebalancea el árbol aplicando las rotaciones necesarias.
fn rebalancear(mut nodo: Box<Nodo>) -> Box<Nodo> {
    let balance = obtener_balance(&nodo);

    // Caso izquierda-izquierda (LL).
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
        return rotar_derecha(nodo);
    }
    // Caso derecha-derecha (RR).
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
        return rotar_izquierda(nodo);
    }
    // Caso izquierda-derecha (LR).
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso derecha-izquierda (RL).
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}

// Elimina un nodo del árbol y rebalancea el subárbol.
// Casos:
// 1. Nodo hoja: se elimina directamente.
// 2. Nodo con un hijo: el hijo ocupa su lugar.
// 3. Nodo con dos hijos: se reemplaza con el sucesor in-order y luego se elimina ese sucesor.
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
        match (nodo.izquierdo.take(), nodo.derecho.take()) {
            // Caso 1: nodo hoja.
            (None, None) => return None,
            // Caso 2a: solo hijo derecho.
            (None, Some(hijo_derecho)) => return Some(hijo_derecho),
            // Caso 2b: solo hijo izquierdo.
            (Some(hijo_izquierdo), None) => return Some(hijo_izquierdo),
            // Caso 3: dos hijos.
            (Some(hijo_izquierdo), Some(hijo_derecho)) => {
                //obtener sucesor in-order (mínimo del subárbol derecho)
                let libro_sucesor = encontrar_minimo(&hijo_derecho).libro.clone();
                //reemplazar el libro actual
                nodo.libro = libro_sucesor.clone();
                nodo.izquierdo = Some(hijo_izquierdo);
                // eliminar el sucesor del subárbol derecho.
                nodo.derecho = eliminar(Some(hijo_derecho), libro_sucesor.isbn);
            }
        }
    }

    // Actualizar altura y rebalancear
    actualizar_altura(&mut nodo);
    Some(rebalancear(nodo))
}

// ============================================================
//       FASE 4 – Opción A: Busqueda por rango de ISBNs
// ============================================================
//
// Busca los libros cuyos ISBNs estén dentro del rango [min, max] aprovechando
// el orden del AVL recorriendo solo las ramas donde puede haber resultado
fn buscar_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> Vec<&Libro> {
    let mut resultados = Vec::new();

    let nodo_actual = match nodo.as_ref() {
        None => return resultados,
        Some(n) => n,
    };
    if nodo_actual.libro.isbn > min {
        resultados.extend(buscar_rango(&nodo_actual.izquierdo, min, max));
    }
    if nodo_actual.libro.isbn >= min && nodo_actual.libro.isbn <= max {
        resultados.push(&nodo_actual.libro);
    }
    if nodo_actual.libro.isbn < max {
        resultados.extend(buscar_rango(&nodo_actual.derecho, min, max));
    }
    resultados
}

// ============================================================
//                         PRUEBAS
// ============================================================
fn main() {
    let mut raiz: Option<Box<Nodo>> = None;

    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];

    println!("--- Sistema de Inventario de Librería (AVL) ---\n");

    for (isbn, titulo) in datos {
        let libro = Libro {
            isbn,
            titulo: titulo.to_string(),
        };
        raiz = Some(insertar(raiz.take(), libro));
    }

    println!("Árbol inicial (in-order visual, derecha arriba):");
    imprimir(&raiz, 0);

    // ----------------------------------------------------------
    // Prueba FASE 2 – Búsqueda
    // ----------------------------------------------------------
    println!("\n--- Pruebas de Búsqueda ---\n");

    match buscar(&raiz, 25) {
        Some(libro) => println!("Encontrado  → ISBN {}: {}\n", libro.isbn, libro.titulo),
        None => println!("ISBN 25 no encontrado.\n"),
    }

    match buscar(&raiz, 99) {
        Some(libro) => println!("Encontrado  → ISBN {}: {}\n", libro.isbn, libro.titulo),
        None => println!("ISBN 99 no encontrado.\n"),
    }

    let arbol_vacio: Option<Box<Nodo>> = None;

    match buscar(&arbol_vacio, 10) {
        Some(_) => println!("Encontrado en árbol vacio.\n"),
        None => println!("No se encontró ningún libro (el árbol está vacío).\n"),
    }

    // ----------------------------------------------------------
    // Pruebas FASE 3 – Eliminación
    // ----------------------------------------------------------
    println!("\n--- Pruebas de Eliminación ---\n");

    // Eliminar nodo hoja
    raiz = eliminar(raiz.take(), 2);
    println!("Árbol tras eliminar ISBN 2 (nodo hoja):\n");
    imprimir(&raiz, 0);

    // Eliminar nodo con dos hijos
    raiz = eliminar(raiz.take(), 20);
    println!("\nÁrbol tras eliminar ISBN 20 (nodo con dos hijos):\n");
    imprimir(&raiz, 0);

    // Eliminar nodo con un hijo (luego de eliminar 2)
    raiz = eliminar(raiz.take(), 5);
    println!("\nÁrbol tras eliminar ISBN 5 (nodo con un hijo):\n");
    imprimir(&raiz, 0);

    // Intentar eliminar un ISBN inexistente.
    raiz = eliminar(raiz.take(), 983);
    println!("\nÁrbol tras intentar eliminar ISBN 983 (NO existe, no cambia):\n");
    imprimir(&raiz, 0);

    // ----------------------------------------------------------
    // Prueba FASE 4 – Búsqueda por rango
    // ----------------------------------------------------------
    println!("\n--- Búsqueda por rango de ISBNs ---\n");

    let resultados = buscar_rango(&raiz, 10, 30);

    println!("Libros con ISBN entre 10 y 30:\n");
    for libro in resultados {
        println!("ISBN {}: {}\n", libro.isbn, libro.titulo);
    }
}
