use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::process;

/*
 * Pego as linhas que importam no arquivo, no caso, os dos carrinhos e ids, junto a matrix
 */
fn meaningful_lines(file_contents: &str) -> impl Iterator<Item = &str> {
    file_contents
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
}

/*
 * Pegando os nomes e ids dos carrinhos
 */

fn get_names_and_ids(
    v_name: &mut Vec<String>,
    v_ids: &mut Vec<usize>,
    file_contents: &str,
) -> Result<usize, String> {
    let mut lines = meaningful_lines(file_contents);

    let n: usize = lines
        .next()
        .ok_or("arquivo vazio")?
        .parse()
        .map_err(|_| "a primeira linha deve conter a quantidade de nos (inteiro positivo)")?;

    if n == 0 {
        return Err("a quantidade de nos deve ser positiva".into());
    }

    v_name.clear();
    v_ids.clear();

    for i in 0..n {
        let line = lines
            .next()
            .ok_or_else(|| format!("faltam linhas de nomes: esperado {n}, lidas {i}"))?;

        // O nome e tudo o que vem depois do primeiro espaco em branco.
        let (id_str, name) = line
            .split_once(char::is_whitespace)
            .ok_or_else(|| format!("linha {} do cadastro sem nome: \"{line}\"", i + 2))?;

        let id: usize = id_str
            .parse()
            .map_err(|_| format!("ID invalido na linha {}: \"{id_str}\"", i + 2))?;

        if id != i {
            return Err(format!(
                "ID do no nao corresponde a posicao: esperado {i}, encontrado {id}"
            ));
        }

        v_ids.push(id);
        v_name.push(name.trim().to_string());
    }

    Ok(n)
}

/*
 * Crio a matrix de distancia baseada no arquivo de distancias fornecido.
 */

fn get_dist_matrix(mtx_dist: &mut Vec<Vec<f64>>, file_contents: &str) -> Result<(), String> {
    let mut lines = meaningful_lines(file_contents);

    let n: usize = lines
        .next()
        .ok_or("arquivo vazio")?
        .parse()
        .map_err(|_| "a primeira linha deve conter a quantidade de nos")?;

    // pula o cadastro de nomes
    for _ in 0..n {
        lines.next().ok_or("arquivo termina antes da matriz")?;
    }

    // a matriz e lida token a token, independente de como as linhas foram quebradas
    let mut values: Vec<f64> = Vec::with_capacity(n * n);
    for line in lines {
        for tok in line.split_whitespace() {
            let v: f64 = tok
                .parse()
                .map_err(|_| format!("valor de distancia invalido: \"{tok}\""))?;
            if !v.is_finite() || v < 0.0 {
                return Err(format!(
                    "distancia invalida (negativa ou nao finita): {tok}"
                ));
            }
            values.push(v);
        }
    }

    if values.len() != n * n {
        return Err(format!(
            "a matriz deveria ter {n}x{n} = {} valores, mas tem {}",
            n * n,
            values.len()
        ));
    }

    mtx_dist.clear();
    mtx_dist.extend(values.chunks(n).map(|row| row.to_vec()));

    Ok(())
}

/*
 * Gerando a matrix de adjacencia,
 * usando o reach informado pelo usario para definir as conexoes de cada no
 */
fn get_adj_matrix(mtx_dist: &Vec<Vec<f64>>, mtx_adj: &mut Vec<Vec<u8>>, reach: f64) -> usize {
    let n = mtx_dist.len();
    *mtx_adj = vec![vec![0u8; n]; n];

    let mut edges = 0;
    for i in 0..n {
        for j in (i + 1)..n {
            if mtx_dist[i][j] < reach && mtx_dist[j][i] < reach {
                mtx_adj[i][j] = 1;
                mtx_adj[j][i] = 1;
                edges += 1;
            }
        }
    }
    edges
}

/*
 * Conferindo se e transitivo, caso negativo, nao sera um grafo conexo
 */
fn transitive_closure(mtx_adj: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let n = mtx_adj.len();
    let mut closure: Vec<Vec<u8>> = mtx_adj.to_vec();

    for k in 0..n {
        for i in 0..n {
            if closure[i][k] == 1 {
                for j in 0..n {
                    if closure[k][j] == 1 {
                        closure[i][j] = 1;
                    }
                }
            }
        }
    }

    closure
}

/*
 * Base da heuristica. Utilo a enumeracao abaixo para deixar mais claro cada passo da heuristica.
 */
#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    White, // nao coberto
    Gray,  // coberto (vizinho de um no preto), candidato a entrar no CDS
    Black, // pertence ao CDS
}

/*
 * Conferindo se posso colocar um novo no no cds
 */
fn paint_black(mtx_adj: &[Vec<u8>], colors: &mut [Color], node: usize) -> usize {
    let mut covered = 0;
    if colors[node] == Color::White {
        covered += 1;
    }
    colors[node] = Color::Black;

    for v in 0..mtx_adj.len() {
        if mtx_adj[node][v] == 1 && colors[v] == Color::White {
            colors[v] = Color::Gray;
            covered += 1;
        }
    }
    covered
}

/*
 * Heurisitica a ser implementada. Ela segue a ideia gulosa, onde pegaremos um novo no
 * se o mesmo nos de acesso a cada vez mais nos. Entao, usamos as ideias das cores acima
 * para facilitar a ideia dos conjuntos da heuristica.
 */
fn guha_khuller_cds(mtx_adj: &[Vec<u8>]) -> Vec<usize> {
    let n = mtx_adj.len();
    if n == 0 {
        return Vec::new();
    }

    let degree = |u: usize| mtx_adj[u].iter().filter(|&&x| x == 1).count();

    // no de maior grau (primeiro encontrado em caso de empate)
    let mut start = 0;
    let mut best_deg = degree(0);
    for u in 1..n {
        let d = degree(u);
        if d > best_deg {
            best_deg = d;
            start = u;
        }
    }

    let mut colors = vec![Color::White; n];
    let mut cds = vec![start];
    let mut uncovered = n - paint_black(mtx_adj, &mut colors, start);

    while uncovered > 0 {
        // no cinza com maior ganho (vizinhos brancos)
        let mut best: Option<(usize, usize)> = None; // (no, ganho)
        for u in 0..n {
            if colors[u] != Color::Gray {
                continue;
            }
            let gain = (0..n)
                .filter(|&v| mtx_adj[u][v] == 1 && colors[v] == Color::White)
                .count();
            if gain > 0 && best.map_or(true, |(_, g)| gain > g) {
                best = Some((u, gain));
            }
        }

        match best {
            Some((u, _)) => {
                uncovered -= paint_black(mtx_adj, &mut colors, u);
                cds.push(u);
            }
            None => break, // so ocorre se o grafo for desconexo
        }
    }

    cds
}
/*
 * Verifico se ele realmente e o dominante
 */
fn verify_cds(mtx_adj: &[Vec<u8>], cds: &[usize]) -> bool {
    let n = mtx_adj.len();
    if cds.is_empty() {
        return false;
    }

    let mut in_cds = vec![false; n];
    for &u in cds {
        in_cds[u] = true;
    }

    // dominante: todo no esta no CDS ou tem um vizinho no CDS
    let dominating = (0..n).all(|u| in_cds[u] || (0..n).any(|v| in_cds[v] && mtx_adj[u][v] == 1));
    if !dominating {
        return false;
    }

    // conexo: BFS restrita aos nos do CDS
    let mut seen = vec![false; n];
    let mut queue = VecDeque::new();
    seen[cds[0]] = true;
    queue.push_back(cds[0]);
    let mut count = 1;
    while let Some(u) = queue.pop_front() {
        for v in 0..n {
            if in_cds[v] && !seen[v] && mtx_adj[u][v] == 1 {
                seen[v] = true;
                count += 1;
                queue.push_back(v);
            }
        }
    }

    count == cds.iter().collect::<std::collections::HashSet<_>>().len()
}

fn is_connected(mtx_adj: &[Vec<u8>]) -> bool {
    let n = mtx_adj.len();
    if n == 0 {
        return false;
    }

    let closure = transitive_closure(mtx_adj);

    (0..n).all(|i| (0..n).all(|j| i == j || closure[i][j] == 1))
}

/*
 * Saida DOT do grafo.
 */
fn dot_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_dot_file(
    path: &str,
    v_ids: &[usize],
    v_name: &[String],
    mtx_adj: &[Vec<u8>],
    cds: &[usize],
    reach: f64,
) -> std::io::Result<()> {
    let n = mtx_adj.len();
    let mut in_cds = vec![false; n];
    for &u in cds {
        in_cds[u] = true;
    }

    let mut out = String::new();
    out.push_str("graph CDS {\n");
    out.push_str(&format!(
        "    // alcance = {reach}, nos = {n}, tamanho do CDS = {}\n",
        cds.len()
    ));
    out.push_str("    layout=sfdp;\n    overlap=false;\n    splines=false;\n");
    out.push_str("    node [shape=circle, style=filled, fillcolor=white, fontsize=8];\n");
    out.push_str("    edge [color=gray70];\n\n");

    for u in 0..n {
        let label = dot_escape(&v_name[u]);
        if in_cds[u] {
            out.push_str(&format!(
                "    n{} [label=\"{label}\", tooltip=\"id {}\", fillcolor=tomato, penwidth=2];\n",
                v_ids[u], v_ids[u]
            ));
        } else {
            out.push_str(&format!(
                "    n{} [label=\"{label}\", tooltip=\"id {}\"];\n",
                v_ids[u], v_ids[u]
            ));
        }
    }
    out.push('\n');

    for i in 0..n {
        for j in (i + 1)..n {
            if mtx_adj[i][j] != 1 {
                continue;
            }
            let attrs = match (in_cds[i], in_cds[j]) {
                (true, true) => " [color=red, penwidth=2.5]",
                (false, false) => " [color=gray85, style=dashed]",
                _ => "",
            };
            out.push_str(&format!("    n{} -- n{}{attrs};\n", v_ids[i], v_ids[j]));
        }
    }

    out.push_str("}\n");

    let mut file = File::create(path)?;
    file.write_all(out.as_bytes())
}

fn fail(msg: &str) -> ! {
    eprintln!("[ERROR] {msg}");
    process::exit(1);
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("[USAGE] ./main <arquivo-dist.dat> <alcance> <arquivo-saida.dot>");
        process::exit(1);
    }

    let reach: f64 = match args[2].parse::<f64>() {
        Ok(r) if r.is_finite() && r > 0.0 => r,
        _ => fail("alcance invalido! Informe um numero real positivo."),
    };
    let output_file_name: String = args[3].to_owned();

    let mut dist_file = File::open(&args[1])?;
    let mut contents = String::new();
    dist_file.read_to_string(&mut contents)?;

    let mut v_name: Vec<String> = Vec::new();
    let mut v_ids: Vec<usize> = Vec::new();
    let mut mtx_dist: Vec<Vec<f64>> = Vec::new();
    let mut mtx_adj: Vec<Vec<u8>> = Vec::new();

    let n = get_names_and_ids(&mut v_name, &mut v_ids, &contents)
        .unwrap_or_else(|e| fail(&format!("falha ao ler os nos: {e}")));
    get_dist_matrix(&mut mtx_dist, &contents)
        .unwrap_or_else(|e| fail(&format!("falha ao ler a matriz de distancias: {e}")));

    let edges = get_adj_matrix(&mtx_dist, &mut mtx_adj, reach);
    println!("Nos: {n} | Arestas (alcance {reach}): {edges}");

    if !is_connected(&mtx_adj) {
        fail(
            "o grafo nao e conexo para esse alcance, impossivel encontrar um CDS! Aumente o alcance.",
        );
    }

    let cds = guha_khuller_cds(&mtx_adj);

    println!(
        "CDS encontrado com {} nos ({:.1}% do grafo), valido: {}",
        cds.len(),
        100.0 * cds.len() as f64 / n as f64,
        if verify_cds(&mtx_adj, &cds) {
            "sim"
        } else {
            "NAO"
        }
    );
    for &u in &cds {
        println!("  {} {}", v_ids[u], v_name[u]);
    }

    write_dot_file(&output_file_name, &v_ids, &v_name, &mtx_adj, &cds, reach)?;
    println!("Arquivo DOT gerado em: {output_file_name}");

    Ok(())
}
