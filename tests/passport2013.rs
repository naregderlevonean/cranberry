#[test]
fn pangram() {
    let expected = "V chashchakh iuga zhil by tsitrus? Da, no falshivyi ekzempliar!";
    let source = "В чащах юга жил бы цитрус? Да, но фальшивый экземпляр!";
    let fact = cranberry::Scheme::Passport2013.init().process(source);
    assert_eq!(expected, fact);
}
