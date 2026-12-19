use base64::{Engine, engine::general_purpose::STANDARD};
use glifo::{Frame, project::*};
use serde_json::{Value, json};
use std::{io, process::Command, time::Instant};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn list() -> Vec<Value> {
    let mut tools = vec![];
    let mut add = |name: &str, description: &str, properties: Value, required: &[&str]| {
        tools.push(json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false}}))
    };
    let integer = |lo: i32, hi: i32| json!({"type":"integer","minimum":lo,"maximum":hi});
    let index = integer(0, 11);
    let duration = integer(100, 14000);
    let ms = integer(0, 13999);
    let file =
        json!({"type":"string","description":"Somente o nome do arquivo dentro de Wallpapers"});
    let color = integer(0, 0xffffff);
    let pose = json!({"type":"object","properties":{"x":integer(-320,320),"y":integer(-120,120),"scale":integer(10,300),"opacity":integer(0,100)},"additionalProperties":false});
    let effect = json!({"type":"string","enum":["none","float","pulse"]});
    let mut layer = json!({"source":{"type":"string","description":"Arquivo .glifo, texto ASCII ou linhas de desenho .:-=+*~/|xoO018XAWM%#@"},"pose":pose,"color":color,"visible":{"type":"boolean"},"effect":effect});
    add(
        "get_project",
        "Ler projeto ativo, camadas da base ao topo e nomes de mídias locais. Índices começam em zero.",
        json!({}),
        &[],
    );
    add(
        "create_project",
        "Iniciar um projeto vazio. Guarda uma cópia do anterior se houver camadas.",
        json!({"duration_ms":duration}),
        &[],
    );
    add(
        "open_project",
        "Abrir cópia .glifo-project preservando o projeto anterior.",
        json!({"file":file}),
        &["file"],
    );
    add(
        "save_project",
        "Salvar cópia .glifo-project com nome novo. Edições já aparecem no Studio.",
        json!({"file":file}),
        &["file"],
    );
    add(
        "import_media",
        "Adicionar imagem, GIF, vídeo local ou arquivo .glifo como camada. Mídia deve estar em Wallpapers.",
        json!({"file":file}),
        &["file"],
    );
    layer["kind"] = json!({"type":"string","enum":["clip","stars","particles","text","drawing"]});
    add(
        "add_layer",
        "Adicionar camada ao topo. Posição em células do centro, escala e opacidade em %, cor RGB inteira.",
        layer.clone(),
        &["kind"],
    );
    layer.as_object_mut().unwrap().remove("kind");
    layer["index"] = index.clone();
    add(
        "update_layer",
        "Editar propriedades da camada. Campos omitidos permanecem iguais.",
        layer,
        &["index"],
    );
    add(
        "remove_layer",
        "Excluir uma camada do projeto.",
        json!({"index":index}),
        &["index"],
    );
    add(
        "move_layer",
        "Mover camada para o índice de destino.",
        json!({"index":index,"to":index}),
        &["index", "to"],
    );
    add(
        "add_effect",
        "Definir o efeito animado da camada.",
        json!({"index":index,"effect":effect}),
        &["index", "effect"],
    );
    add(
        "set_palette",
        "Definir a cor multiplicadora da camada em RGB inteiro. Branco preserva as cores.",
        json!({"index":index,"color":color}),
        &["index", "color"],
    );
    add(
        "add_keyframe",
        "Interpolar posição, escala ou opacidade até o instante em ms. Zero edita a base.",
        json!({"index":index,"ms":ms,"pose":pose}),
        &["index", "ms", "pose"],
    );
    add(
        "get_preview",
        "Renderizar prévia PNG da composição em 1280 × 720.",
        json!({"ms":ms}),
        &[],
    );
    add(
        "get_performance",
        "Medir tempo de composição de 60 grades ASCII locais, sem GPU ou apresentação no desktop.",
        json!({}),
        &[],
    );
    add(
        "export_wallpaper",
        "Gerar wallpaper .glifo sem alterar os monitores. O arquivo deve ter nome novo.",
        json!({"file":file}),
        &["file"],
    );
    #[cfg(windows)]
    add(
        "apply_wallpaper",
        "Solicitar prévia no monitor escolhido do Studio aberto. Só o clique local em Aplicar altera o desktop.",
        json!({"monitor":integer(1,64)}),
        &["monitor"],
    );
    tools
}

fn check(value: &Value, schema: &Value) -> Result<()> {
    let valid = match schema["type"].as_str() {
        Some("object") => {
            let obj = value.as_object().ok_or("Objeto esperado")?;
            if let Some(required) = schema["required"].as_array() {
                for key in required {
                    if !obj.contains_key(key.as_str().unwrap()) {
                        return Err(format!("Falta {key}").into());
                    }
                }
            }
            for (k, v) in obj {
                let spec = schema["properties"]
                    .get(k)
                    .ok_or_else(|| format!("Campo desconhecido: {k}"))?;
                check(v, spec)?
            }
            true
        }
        Some("integer") => value.as_i64().is_some_and(|v| {
            v >= schema["minimum"].as_i64().unwrap() && v <= schema["maximum"].as_i64().unwrap()
        }),
        Some("string") => {
            value.is_string() && schema["enum"].as_array().is_none_or(|a| a.contains(value))
        }
        Some("boolean") => value.is_boolean(),
        _ => false,
    };
    if !valid {
        return Err("Valor inválido ou fora do intervalo".into());
    }
    Ok(())
}

fn media(name: &str) -> bool {
    matches!(
        name.rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .as_deref(),
        Some(
            "glifo"
                | "gif"
                | "png"
                | "apng"
                | "jpg"
                | "jpeg"
                | "webp"
                | "mp4"
                | "mov"
                | "m4v"
                | "avi"
                | "wmv"
                | "webm"
        )
    )
}
fn import(s: &Session, file: &str) -> Result<String> {
    let input = local_file(s.folder(), file)?;
    if !media(file) || !input.is_file() {
        return Err("Mídia local inválida".into());
    }
    if file.to_ascii_lowercase().ends_with(".glifo") {
        return Ok(file.to_owned());
    }
    let name = s.next_name("glifo");
    let mut cmd = Command::new(std::env::current_exe()?.with_file_name("glifo-create.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let result = cmd.arg(input).arg(s.folder().join(&name)).output()?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned().into());
    }
    Ok(name)
}
fn preview(s: &Session, ms: u32) -> Result<Value> {
    let mut frame = Frame::new(1280, 720, 4);
    s.composition().preview(ms, &mut vec![], &mut frame);
    let rgb: Vec<u8> = frame
        .pixels()
        .iter()
        .flat_map(|c| [(*c >> 16) as u8, (*c >> 8) as u8, *c as u8])
        .collect();
    let mut data = vec![];
    {
        let mut encoder = png::Encoder::new(&mut data, 1280, 720);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.write_header()?.write_image_data(&rgb)?;
    }
    Ok(json!({"type":"image","mimeType":"image/png","data":STANDARD.encode(data)}))
}
fn text(v: Value) -> Value {
    json!({"type":"text","text":v.to_string()})
}
fn merge_pose(pose: &mut Pose, patch: &Value) -> Result<()> {
    let mut raw = serde_json::to_value(*pose)?;
    for (k, v) in patch.as_object().ok_or("Pose inválida")? {
        raw[k] = v.clone()
    }
    *pose = serde_json::from_value(raw)?;
    Ok(())
}
pub fn call(s: &mut Session, name: &str, args: &Value, schema: &Value) -> Result<Value> {
    check(args, schema)?;
    s.sync()?;
    let mut p = s.project().clone();
    let index = args["index"].as_u64().unwrap_or_default() as usize;
    let ms = args["ms"].as_u64().unwrap_or_default() as u32;
    let file = args["file"].as_str().unwrap_or_default();
    let mut backup = None;
    match name {
        #[cfg(windows)]
        "apply_wallpaper" => {
            use windows_sys::Win32::UI::WindowsAndMessaging::*;
            let monitor = args["monitor"].as_u64().unwrap() as usize;
            if s.folder() != std::env::current_exe()?.with_file_name("Wallpapers")
                || p.layers.is_empty()
                || !glifo::desktop::monitors()
                    .iter()
                    .any(|m| m.number == monitor)
            {
                return Err("Verifique a pasta padrão, o monitor e as camadas".into());
            }
            unsafe {
                let hwnd = FindWindowW(STUDIO_CLASS, std::ptr::null());
                if hwnd.is_null()
                    || IsWindowVisible(hwnd) == 0
                    || IsIconic(hwnd) != 0
                    || PostMessageW(hwnd, PREPARE_MONITOR, monitor, s.fingerprint()) == 0
                {
                    return Err("Abra o painel do Studio para receber a prévia".into());
                }
            }
            return Ok(text(
                json!({"monitor":monitor,"status":"preview_requested","applied":false,"message":"Confira a prévia no painel e clique em Aplicar."}),
            ));
        }
        "get_project" => {
            let files: Vec<_> = s
                .folder()
                .read_dir()?
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| media(n) || n.ends_with(".glifo-project"))
                .take(256)
                .collect();
            return Ok(text(json!({"project":p,"files":files})));
        }
        "save_project" => {
            s.snapshot(file)?;
            return Ok(text(json!({"saved":file})));
        }
        "get_preview" => return preview(s, ms),
        "get_performance" => {
            let mut grid = Vec::new();
            let start = Instant::now();
            for i in 0..60 {
                s.composition().render(i * p.duration_ms / 60, &mut grid);
                std::hint::black_box(&grid);
            }
            return Ok(text(
                json!({"samples":60,"mean_composition_us":start.elapsed().as_secs_f64()*1e6/60.,"grid_bytes":grid.len()*4}),
            ));
        }
        "export_wallpaper" => {
            if !file.ends_with(".glifo") {
                return Err("Use a extensão .glifo".into());
            }
            let path = local_file(s.folder(), file)?;
            let clip = s.composition().bake()?;
            clip.save(&path)?;
            return Ok(text(
                json!({"file":file,"frames":clip.count(),"duration_ms":clip.duration()}),
            ));
        }
        "create_project" | "open_project" => {
            if !p.layers.is_empty() {
                let n = s.next_name("glifo-project");
                s.snapshot(&n)?;
                backup = Some(n);
            }
            p = if name == "create_project" {
                Project {
                    duration_ms: args["duration_ms"].as_u64().unwrap_or(6000) as u32,
                    ..Default::default()
                }
            } else {
                if !file.ends_with(".glifo-project") {
                    return Err("Use .glifo-project".into());
                }
                read_project(&local_file(s.folder(), file)?)?
            };
        }
        "import_media" => {
            if p.layers.len() >= MAX_LAYERS {
                return Err("Máximo de camadas atingido".into());
            }
            let source = import(s, file)?;
            p.layers.push(Layer {
                kind: Kind::Clip,
                source,
                ..Default::default()
            })
        }
        "add_layer" => p.layers.push(serde_json::from_value(args.clone())?),
        _ => {
            let layer = p
                .layers
                .get_mut(index)
                .ok_or(io::Error::other("Camada inexistente"))?;
            match name {
                "remove_layer" => {
                    p.layers.remove(index);
                }
                "move_layer" => {
                    let to = args["to"].as_u64().unwrap() as usize;
                    if to >= p.layers.len() {
                        return Err("Destino inválido".into());
                    }
                    let item = p.layers.remove(index);
                    p.layers.insert(to, item);
                }
                "add_keyframe" => {
                    if ms >= p.duration_ms {
                        return Err("Instante fora da duração".into());
                    }
                    let mut pose = layer.at(ms, p.duration_ms);
                    merge_pose(&mut pose, &args["pose"])?;
                    layer.set_key(ms, pose)
                }
                "update_layer" | "add_effect" | "set_palette" => {
                    if let Some(pose) = args.get("pose") {
                        merge_pose(&mut layer.pose, pose)?
                    }
                    if let Some(color) = args["color"].as_u64() {
                        layer.color = color as u32
                    }
                    if let Some(b) = args["visible"].as_bool() {
                        layer.visible = b
                    }
                    if let Some(source) = args["source"].as_str() {
                        layer.source = source.to_owned()
                    }
                    if let Some(effect) = args.get("effect") {
                        layer.effect = serde_json::from_value(effect.clone())?
                    }
                }
                _ => return Err("Ferramenta desconhecida".into()),
            }
        }
    }
    s.commit(p)?;
    Ok(text(
        json!({"saved":LIVE,"layers":s.project().layers.len(),"backup":backup}),
    ))
}
