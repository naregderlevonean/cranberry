#[test]
fn pangram() {
    let expected = "V čaščah juga žil by citrus? Da, no fal'šivyj èkzempljar!";
    let source = "В чащах юга жил бы цитрус? Да, но фальшивый экземпляр!";
    let fact = cranberry::Scheme::Ost8483.init().process(source);
    assert_eq!(expected, fact);
}
