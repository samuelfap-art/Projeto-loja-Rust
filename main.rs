use std::io;
use std::fs;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use std::thread;

enum Categoria{
    Alimentacao,
    Higiene,
    Limpeza,
}

struct Artigo {
    nome: String,
    preco: f64,
    categoria: Categoria,
}

trait Descrição {
    fn descrever (&self);
}

impl Descrição for Artigo {
    fn descrever (&self){
        let categoria = match self.categoria {
            Categoria::Alimentacao => "Alimentação",
            Categoria::Higiene => "Higiene",
            Categoria::Limpeza => "Limpeza",
        };
        println!("{} - {:.2} € - {} - {}", self.nome, self.preco, categoria, classificar_preco(self.preco));
    }
}

fn ler_ficheiro(compras: &mut Vec<Artigo>){
    match fs::read_to_string("compras.txt"){
        Ok(conteudo) => {
            for linha in conteudo.lines(){
                let partes: Vec<&str> = linha.split(';').collect();
                if partes.len()!=3 {
                    println!("Linha inválida no ficheiro: {}", linha);
                    continue;
                }
                let nome = partes[0].to_string();
                if nome.trim().is_empty(){
                    println!("Produto sem nome no ficheiro");
                    continue;
                }
                let preco: f64 = match partes[1].parse::<f64>(){
                    Ok(valor) if valor.is_finite() && valor > 0.0 => valor, _ => {
                        println!("Preço inválido no ficheiro.");
                        continue;
                    }
                };

                let categoria = match partes [2].trim(){
                    "Alimentacao" => Categoria::Alimentacao,
                    "Higiene" => Categoria::Higiene,
                    "Limpeza" => Categoria::Limpeza,
                    _ => {
                        println!("Categoria inválida no ficheiro.");
                        continue;
                    }
                };

                let item = Artigo {
                    nome: nome,
                    preco: preco,
                    categoria: categoria,
                };

                compras.push(item);
            }
        }
        Err(_) => {
            println!("Ainda não existe uma lista guardada.");
        }
    }
}

fn guardar_ficheiro (compras: &Vec<Artigo>) -> std::io::Result<()>{
    let mut texto = String::new();

    for produto in compras {
        let categoria = match produto.categoria{
            Categoria::Alimentacao => "Alimentacao",
            Categoria::Higiene => "Higiene",
            Categoria::Limpeza => "Limpeza",
        };

        texto.push_str(&format!("{};{};{}\n", produto.nome, produto.preco, categoria));
    }

    fs::write("compras.txt", texto)?;
    let conteudo = fs::read_to_string("compras.txt")?;
    println!("Conteudo guardado:\n{}", conteudo);
    Ok(())
}

fn mostrar_menu(){
    println!();
    println!("1 - Adicionar produto");
    println!("2 - Ver lista");
    println!("3 - Sair");
    println!("4 - Remover produto");
    println!("5 - Editar produto");
    println!("6 - Total de compras");
    println!("7 - Ordenar por preço");
    println!("8 - Mostrar artigo mais caro");
    println!("9 - Contar artigos acima de 10 €");
    println!("10 - Contar artigos por categoria");
    println!();
}

fn mostrar_lista (compras: &Vec<Artigo>){
    for produto in compras{
        produto.descrever();
    }
}

fn ordenar_produtos(compras: &mut Vec<Artigo>){
    compras.sort_by(|a, b| a.preco.partial_cmp(&b.preco).unwrap());
}

macro_rules! mostrar_total {
    ($valor:expr) => {
        println!("O total de compras é {:.2} €.", $valor);
    };
}

fn total_compras(compras: &Vec<Artigo>){
    let mut total = 0.0;
    for produto in compras.iter() {
        total += produto.preco;
    }

    println!("Lista de compras e total:");
    let mut numero = 1;
    for produto in compras.iter() {
        println!("{}. {} - {} €", numero, produto.nome, produto.preco);
        numero+=1;
    }

    println!("Tem um total de {} produtos.", contar_elementos(compras));
    mostrar_total!(total);
    let media = estatisticas::calcular_media(total, compras.len());
    println!("O preço médio dos artigos é {:.2} €.", media);
    println!();
}

fn editar_produto(compras: &mut Vec<Artigo>){
    println!("Editar produtos:");
    let mut numero = 1;
    for produto in compras.iter() {
        println!("{}. {} - {:.2}", numero, produto.nome, produto.preco);
        numero += 1;
    }

    println!("Qual o número do produto a editar?");
    let mut escolha_produto = String::new();
    io::stdin().read_line(&mut escolha_produto).unwrap();

    let escolha_produto:i32 = match escolha_produto.trim().parse::<i32>(){
        Ok(valor) => valor,
        Err(_) => {
            println!("Valor invalido");
            return;
        }
    };

    if escolha_produto < 1 || escolha_produto > compras.len() as i32 {
        println!("Produto inválido");
        return;
    }
    println!("Indique novo nome de produto");
    let mut novo_nome = String::new();
    io::stdin().read_line(&mut novo_nome).unwrap();
    let novo_nome = novo_nome.trim().to_string();
    if novo_nome.is_empty(){
        println!("Nome do produto inválido.");
        return;
    }

    println!("Novo preço do produto:");
    let mut novo_preco = String::new();
    io::stdin().read_line(&mut novo_preco).unwrap();

    let novo_preco: f64 = match novo_preco.trim().parse::<f64>() {
        Ok(valor) if valor.is_finite() && valor > 0.0 => valor,
        _ => {
            println!("Preço inválido");
            return;
        }
    };

    let posicao = escolha_produto -1;
    compras[posicao as usize].nome = novo_nome;
    compras[posicao as usize].preco = novo_preco;
    println!("Produto editado.");

    println!();
}

fn remover_produto(compras: &mut Vec<Artigo>) {
    let mut produto = String::new();

    println!("Remover produto. Qual o produto a remover?");
    io::stdin().read_line(&mut produto).unwrap();

    let produto = produto.trim().to_string();

    if let Some(posicao) = compras.iter().position(|x| x.nome == produto) {

        println!("Produto encontrado, deseja remover? S/N");

        let mut confirmacao = String::new();
        io::stdin().read_line(&mut confirmacao).unwrap();

        let confirmacao = confirmacao.trim();

        if confirmacao == "S" || confirmacao == "s" {
            compras.remove(posicao);
            println!("Produto removido");
        }

    } else {
        println!("Produto não encontrado");
    }
}

fn adicionar_produto(compras: &mut Vec<Artigo>){
    println!("Adicionar produto");
    println!("Indique o nome do produto");
    let mut produto = String::new();
    io::stdin().read_line(&mut produto).unwrap();
    let produto = produto.trim().to_string();
    if produto.is_empty(){
        println!("produto invalido");
        return;
    }

    println!("Indique o preço");
    let mut preco = String::new();
    io::stdin().read_line(&mut preco).unwrap();
    let preco: f64 = match preco.trim().parse::<f64>(){
        Ok(valor) if valor.is_finite() && valor > 0.0 => valor,
        _ => {
            println!("Preço invalido");
            return;
        }
    };

    println!();

    println!("Escolhe a categoria:");
    println!("1 - Alimentação");
    println!("2 - Higiene");
    println!("3 - Limpeza");

    let mut escolha_categoria = String::new();
    io::stdin().read_line(&mut escolha_categoria).unwrap();

    let categoria = match escolha_categoria.trim(){
        "1" => Categoria::Alimentacao,
        "2" => Categoria::Higiene,
        "3" => Categoria::Limpeza,
        _ =>
        {
            println!("Categoria inválida!");
            return;
        }
    };

    let item = criar_artigo_box(produto, preco, categoria);
    compras.push(*item);
}

fn contar_elementos<T>(lista: &Vec<T>) -> usize {
    lista.len()
}

fn artigo_mais_caro<'a>(compras: &'a Vec<Artigo>) -> Option<&'a Artigo> {
    compras.iter().max_by(|a, b| a.preco.partial_cmp(&b.preco).unwrap())
}

fn contar_artigos_caros(compras: &Vec<Artigo>) -> usize {
    compras.iter()
    .filter(|artigo| artigo.preco > 10.0)
    .count()
}

mod estatisticas {
    pub fn calcular_media(total: f64, quantidade: usize) -> f64{
        if quantidade == 0 {
            return 0.0;
        }
        total / quantidade as f64
    }
}

fn contar_por_categoria(compras: &Vec<Artigo>){
    let mut contagem = HashMap::new();

    for artigo in compras{
        let categoria = match artigo.categoria {
            Categoria::Alimentacao => "Alimentação",
            Categoria::Higiene => "Higiene",
            Categoria::Limpeza => "Limpeza",
        };

        let quantidade = contagem.entry(categoria).or_insert(0);
        *quantidade+=1;
    }

    for (categoria, quantidade) in &contagem {
        println!("{}: {} artigos", categoria, quantidade);
    }
}

fn classificar_preco(preco: f64) -> &'static str {
    match preco{
        p if p <= 5.0 => "Economico",
        p if p <= 20.0 => "preco intermedio",
        _ => "Caro",
    }
}

fn criar_artigo_box (nome: String, preco: f64, categoria: Categoria) -> Box<Artigo> {
    Box::new(Artigo{
        nome,
        preco,
        categoria,

    })
}

fn demonstrar_rc() {
    let artigo = Rc::new(RefCell::new(String::from("Cafe")));

    let artigo1 = Rc::clone(&artigo);
    let artigo2 = Rc::clone(&artigo);

    println!("Número de proprietários: {}", Rc::strong_count(&artigo));

    *artigo1.borrow_mut() = String::from("Arroz");

    println!("Artigo original: {}", artigo.borrow());
    println!("Primeira referência: {}", artigo1.borrow());
    println!("Segunda referência: {}", artigo2.borrow());
}
fn calcular_total_thread(compras: &Vec<Artigo>){
    let precos: Vec<f64> = compras.iter()
        .map(|artigo| artigo.preco)
        .collect();

    let tarefa = thread::spawn(move ||{
        let total: f64 = precos.iter().sum();
        total
    });

    match tarefa.join(){
        Ok(total) => println!("Total calculado pela thread: {:.2} €", total),
        Err(_) => println!("Erro ao executar a thread."),
    }
}

async fn calcular_desconto(preco: f64) -> f64 {
    preco*0.90
}

use std::future::Future;
use std::task::{Context, Poll, Wake, Waker};
use std::pin::pin;
use std::sync::Arc;

struct SemDespertar;

impl Wake for SemDespertar{
    fn wake(self: Arc<Self>){}
}

fn executar<F: Future>(futuro: F) -> F::Output {
    let waker = Waker::from(Arc::new(SemDespertar));
    let mut contexto = Context::from_waker(&waker);
    let mut futuro = pin!(futuro);

    match futuro.as_mut().poll(&mut contexto){
        Poll::Ready(resultado) => resultado,
        Poll::Pending => panic!("O Future ainda não terminou."),
    }
}

fn main() {
    let mut compras: Vec<Artigo> = Vec::new();
    ler_ficheiro(&mut compras);
    let desconto = executar(calcular_desconto(20.0));
    println!("Preço com desconto: {:.2} €", desconto);
    demonstrar_rc();

    loop{

        mostrar_menu();
        let mut escolha = String::new();
        io::stdin().read_line(&mut escolha).unwrap();

        let escolha: i32 = match escolha.trim().parse::<i32>(){
            Ok(valor) => valor,
            Err(_) => {
                println!("Valor inválido");
                continue;
            }
        };

        if escolha == 1 {
            adicionar_produto(&mut compras);
        }

        else if escolha == 2 {
            println!("A sua lista inclui: ");
            mostrar_lista(&compras);
            println!();
        }

        else if escolha == 3 {
            println!("Sair");
            break;
        }

        else if escolha == 4 {
            remover_produto(&mut compras);
        }

        else if escolha == 5 {
            editar_produto(&mut compras);
        }

        else if escolha == 6 {
            total_compras(&compras);
            calcular_total_thread(&compras);
        }

        else if escolha == 7 {
            ordenar_produtos(&mut compras);
            mostrar_lista(&compras);
        }

        else if escolha == 8 {
            match artigo_mais_caro(&compras) {
                Some(artigo) => artigo.descrever(),
                None => println!("A lista está vazia."),
            }
        }

        else if escolha == 9 {
            let quantidade = contar_artigos_caros(&compras);
            println!("Existem {} artigos acima de 10 €.", quantidade);
        }

        else if escolha == 10 {
            contar_por_categoria(&compras);
        }

        else {
            println!("Opcao invalida");
        }

    }

    match guardar_ficheiro(&compras) {
        Ok(()) => println!("Ficheiro guardado com sucesso."),
        Err(erro) => println!("Erro ao guardar ficheiro: {}", erro),
    }
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn testar_media(){
        let resultado = estatisticas::calcular_media(30.0, 3);

        assert_eq!(resultado, 10.0);
    }
}
