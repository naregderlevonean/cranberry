#[test]
fn pangram() {
    let expected = "V chashhah juga zhil by citrus? Da, no fal'shivyj ehkzempljar!";
    let source = "В чащах юга жил бы цитрус? Да, но фальшивый экземпляр!";
    let fact = cranberry::Scheme::Gost16876.init().process(source);
    assert_eq!(expected, fact);
}
