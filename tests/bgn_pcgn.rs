
#[test]
fn pangram() {
    let expected = "V chashchakh yuga zhil by tsitrus? Da, no fal'shivyy ekzemplyar!";
    let source = "В чащах юга жил бы цитрус? Да, но фальшивый экземпляр!";
    let fact = cranberry::Scheme::BgnPcgn.init().process(source);
    assert_eq!(expected, fact);
}
