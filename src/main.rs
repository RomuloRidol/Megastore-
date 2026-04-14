use std::io;

struct Produto {
    nome: String,
    preco: f32,
    quantidade: i32,
}

fn main() {
    let mut produtos: Vec<Produto> = Vec::new();

    loop {
        println!("\n=== MEGASTORE ===");
        println!("1 - Cadastrar produto");
        println!("2 - Listar produtos");
        println!("3 - Sair");

        let mut opcao = String::new();
        io::stdin().read_line(&mut opcao).unwrap();

        match opcao.trim() {
            "1" => cadastrar_produto(&mut produtos),
            "2" => listar_produtos(&produtos),
            "3" => {
                println!("Saindo...");
                break;
            }
            _ => println!("Opção inválida!"),
        }
    }
}

fn cadastrar_produto(produtos: &mut Vec<Produto>) {
    let mut nome = String::new();
    let mut preco = String::new();
    let mut quantidade = String::new();

    println!("Nome do produto:");
    io::stdin().read_line(&mut nome).unwrap();

    println!("Preço:");
    io::stdin().read_line(&mut preco).unwrap();

    println!("Quantidade:");
    io::stdin().read_line(&mut quantidade).unwrap();

    let produto = Produto {
        nome: nome.trim().to_string(),
        preco: preco.trim().parse().unwrap_or(0.0),
        quantidade: quantidade.trim().parse().unwrap_or(0),
    };

    produtos.push(produto);

    println!("Produto cadastrado!");
}

fn listar_produtos(produtos: &Vec<Produto>) {
    println!("\n=== PRODUTOS ===");

    if produtos.is_empty() {
        println!("Nenhum produto cadastrado.");
        return;
    }

    for (i, p) in produtos.iter().enumerate() {
        println!(
            "{} - {} | R$ {} | Quantidade: {}",
            i + 1,
            p.nome,
            p.preco,
            p.quantidade
        );
    }
}

