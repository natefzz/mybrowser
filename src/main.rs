pub mod dom;

fn main() {
    use std::collections::HashMap;

    let mut attrs = HashMap::new();
    attrs.insert("id".to_string(), "main".to_string());
    attrs.insert("class".to_string(), "container".to_string());

    let node = dom::elem("div".to_string(), attrs, vec![]);

    println!("{:?}", node);
}
