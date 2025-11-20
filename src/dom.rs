use std::collections::HashMap;

#[derive(Debug)]
pub struct Node {
    pub children: Vec<Node>,
    pub node_type: NodeType,
}

#[derive(Debug)]
pub enum NodeType {
    Element(ElementData), //<div>, <p>
    Text(String),         //'hello'
}

#[derive(Debug)]
pub struct ElementData {
    pub tag_name: String, //"div", "p"
    pub attrs: AttrMap,
}

type AttrMap = HashMap<String, String>; //id:"main", class:"container"

fn text(data: String) -> Node {
    Node {
        children: Vec::new(),
        node_type: NodeType::Text(data),
    }
}

pub fn elem(tag_name: String, attrs: AttrMap, children: Vec<Node>) -> Node {
    Node {
        children,
        node_type: NodeType::Element(ElementData { tag_name, attrs }),
    }
}
