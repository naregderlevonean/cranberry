#[test]
fn pangram() {
    let expected = "V chashchakh yuga zhil by tsitrus? Da, no falshivyy ekzemplyar!";
    let source = "В чащах юга жил бы цитрус? Да, но фальшивый экземпляр!";
    let fact = cranberry::Scheme::Passport1997.init().process(source);
    assert_eq!(expected, fact);
}
