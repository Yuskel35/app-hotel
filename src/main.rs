use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const CLAVE: &str = "hotel_pedidos_v1";
const HABITACIONES: [u32; 12] = [101, 102, 103, 104, 201, 202, 203, 204, 301, 302, 303, 304];

#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Cargo {
    nombre: String,
    cantidad: u32,
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
struct Datos {
    pedidos: BTreeMap<u32, Vec<Cargo>>,
}

fn unidades(d: &Datos, hab: u32) -> u32 {
    d.pedidos
        .get(&hab)
        .map(|l| l.iter().map(|c| c.cantidad).sum())
        .unwrap_or(0)
}

fn cambiar_cantidad(mut datos: Signal<Datos>, hab: u32, i: usize, delta: i32) {
    let mut d = datos.write();
    if let Some(c) = d.pedidos.get_mut(&hab).and_then(|l| l.get_mut(i)) {
        let n = c.cantidad as i32 + delta;
        if n >= 1 {
            c.cantidad = n as u32;
        }
    }
}

fn quitar_cargo(mut datos: Signal<Datos>, hab: u32, i: usize) {
    let mut d = datos.write();
    if let Some(l) = d.pedidos.get_mut(&hab) {
        if i < l.len() {
            l.remove(i);
        }
        if l.is_empty() {
            d.pedidos.remove(&hab);
        }
    }
}

/// Guarda en el almacenamiento persistente de la app (sobrevive al cerrarla).
fn guardar(d: &Datos) {
    if let Ok(json) = serde_json::to_string(d) {
        if let Ok(literal) = serde_json::to_string(&json) {
            let _ = document::eval(&format!("localStorage.setItem('{CLAVE}', {literal});"));
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut datos = use_signal(Datos::default);
    let mut sel = use_signal(|| HABITACIONES[0]);
    let mut nuevo = use_signal(String::new);
    let mut confirmar = use_signal(|| false);
    let mut cargado = use_signal(|| false);

    // Cargar lo guardado al abrir la app
    use_future(move || async move {
        let mut ev = document::eval(&format!(
            "dioxus.send(localStorage.getItem('{CLAVE}'));"
        ));
        if let Ok(Some(texto)) = ev.recv::<Option<String>>().await {
            if let Ok(d) = serde_json::from_str::<Datos>(&texto) {
                datos.set(d);
            }
        }
        cargado.set(true);
    });

    // Guardar automáticamente en cada cambio (solo después de cargar)
    use_effect(move || {
        let d = datos.read().clone();
        if cargado() {
            guardar(&d);
        }
    });

    let mut agregar = move || {
        let nombre = nuevo.read().trim().to_string();
        if nombre.is_empty() {
            return;
        }
        let hab = sel();
        {
            let mut d = datos.write();
            let lista = d.pedidos.entry(hab).or_default();
            if let Some(c) = lista
                .iter_mut()
                .find(|c| c.nombre.to_lowercase() == nombre.to_lowercase())
            {
                c.cantidad += 1;
            } else {
                lista.push(Cargo { nombre, cantidad: 1 });
            }
        }
        nuevo.set(String::new());
    };

    if !cargado() {
        return rsx! {
            style { "{CSS}" }
            div { class: "cargando", "Cargando…" }
        };
    }

    let hab = sel();
    let lista: Vec<Cargo> = datos.read().pedidos.get(&hab).cloned().unwrap_or_default();
    let total: u32 = lista.iter().map(|c| c.cantidad).sum();
    let salas: Vec<(u32, u32, bool)> = HABITACIONES
        .iter()
        .map(|&h| (h, unidades(&datos.read(), h), h == hab))
        .collect();

    rsx! {
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, viewport-fit=cover",
        }
        style { "{CSS}" }

        div { class: "app",
            header { class: "top",
                h1 { "Habitación {hab}" }
                span { class: "total", "{total} unid." }
            }

            div { class: "grid",
                for (h, n, activa) in salas {
                    button {
                        key: "{h}",
                        class: if activa { "hab sel" } else if n > 0 { "hab ocupada" } else { "hab" },
                        onclick: move |_| {
                            sel.set(h);
                            nuevo.set(String::new());
                        },
                        "{h}"
                        if n > 0 {
                            span { class: "badge", "{n}" }
                        }
                    }
                }
            }

            div { class: "entrada",
                input {
                    r#type: "text",
                    placeholder: "Artículo (ej: agua)",
                    autocomplete: "off",
                    value: "{nuevo}",
                    oninput: move |e| nuevo.set(e.value()),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            agregar();
                        }
                    },
                }
                button { class: "btn primario", onclick: move |_| agregar(), "Agregar" }
            }

            div { class: "lista",
                if lista.is_empty() {
                    p { class: "vacio", "Sin cargos en esta habitación." }
                }
                for (i, c) in lista.iter().enumerate() {
                    div { key: "{c.nombre}", class: "fila",
                        span { class: "nombre", "{c.nombre}" }
                        button {
                            class: "mini",
                            onclick: move |_| cambiar_cantidad(datos, hab, i, -1),
                            "−"
                        }
                        span { class: "cant", "{c.cantidad}" }
                        button {
                            class: "mini",
                            onclick: move |_| cambiar_cantidad(datos, hab, i, 1),
                            "+"
                        }
                        button {
                            class: "mini x",
                            onclick: move |_| quitar_cargo(datos, hab, i),
                            "✕"
                        }
                    }
                }
            }

            footer { class: "pie",
                button {
                    class: "btn peligro grande",
                    disabled: total == 0,
                    onclick: move |_| confirmar.set(true),
                    "Eliminar todos los cargos de la habitación"
                }
            }
        }

        if confirmar() {
            div { class: "overlay",
                div { class: "modal",
                    p { "¿Eliminar TODOS los cargos de la habitación {hab}?" }
                    div { class: "acciones",
                        button { class: "btn", onclick: move |_| confirmar.set(false), "Cancelar" }
                        button {
                            class: "btn peligro",
                            onclick: move |_| {
                                datos.write().pedidos.remove(&hab);
                                confirmar.set(false);
                            },
                            "Sí, eliminar"
                        }
                    }
                }
            }
        }
    }
}

const CSS: &str = r#"
* { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
html, body { margin: 0; height: 100%; font-family: system-ui, sans-serif; background: #f2f4f7; color: #1b1f24; }
button { font: inherit; touch-action: manipulation; user-select: none; border: none; cursor: pointer; }
.cargando { display: flex; height: 100vh; align-items: center; justify-content: center; font-size: 20px; }

.app { display: flex; flex-direction: column; height: 100vh; height: 100dvh; }
.top { display: flex; justify-content: space-between; align-items: baseline;
  padding: calc(env(safe-area-inset-top, 0px) + 14px) 16px 8px; }
.top h1 { margin: 0; font-size: 24px; }
.total { color: #5b6573; font-size: 15px; }

.grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; padding: 4px 12px 10px; }
.hab { position: relative; height: 52px; border-radius: 12px; background: #fff; color: #1b1f24;
  font-size: 18px; font-weight: 600; box-shadow: 0 1px 2px rgba(0,0,0,.12); }
.hab.ocupada { background: #ffe9b8; }
.hab.sel { background: #1f6feb; color: #fff; }
.badge { position: absolute; top: -6px; right: -4px; min-width: 22px; height: 22px; padding: 0 6px;
  border-radius: 11px; background: #d93025; color: #fff; font-size: 12px; line-height: 22px; text-align: center; }

.entrada { display: flex; gap: 8px; padding: 0 12px 10px; }
.entrada input { flex: 1; min-width: 0; height: 50px; padding: 0 14px; font-size: 18px;
  border: 2px solid #c9d1db; border-radius: 12px; background: #fff; }
.entrada input:focus { outline: none; border-color: #1f6feb; }

.btn { height: 50px; padding: 0 18px; border-radius: 12px; background: #dde3ea; color: #1b1f24; font-size: 17px; font-weight: 600; }
.btn.primario { background: #1f6feb; color: #fff; }
.btn.peligro { background: #d93025; color: #fff; }
.btn.grande { width: 100%; }
.btn:disabled { opacity: .4; }

.lista { flex: 1; overflow-y: auto; padding: 0 12px; -webkit-overflow-scrolling: touch; }
.vacio { text-align: center; color: #7a8594; margin-top: 30px; }
.fila { display: flex; align-items: center; gap: 8px; background: #fff; border-radius: 12px;
  padding: 8px 10px; margin-bottom: 8px; box-shadow: 0 1px 2px rgba(0,0,0,.1); }
.nombre { flex: 1; font-size: 19px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cant { min-width: 28px; text-align: center; font-size: 20px; font-weight: 700; }
.mini { width: 46px; height: 46px; border-radius: 10px; background: #e8edf3; font-size: 24px; font-weight: 700; color: #1b1f24; }
.mini.x { background: #fde3e1; color: #d93025; font-size: 18px; }

.pie { padding: 8px 12px calc(env(safe-area-inset-bottom, 0px) + 12px); background: #f2f4f7; }

.overlay { position: fixed; inset: 0; background: rgba(0,0,0,.5); display: flex; align-items: center; justify-content: center; padding: 24px; }
.modal { background: #fff; border-radius: 16px; padding: 20px; width: 100%; max-width: 380px; font-size: 18px; }
.acciones { display: flex; gap: 10px; margin-top: 16px; }
.acciones .btn { flex: 1; }
"#;
