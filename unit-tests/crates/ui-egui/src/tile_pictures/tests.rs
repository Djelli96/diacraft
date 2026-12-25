use super::*;
use diacraft_engine::draw::decor::{self, Family};

#[test]
fn the_pictures_of_one_width_are_let_go_for_another() {
    let mut pictures: TilePictures<&str, u8> = TilePictures::default();
    assert_eq!(pictures.kept_or(60, "a", || Some(1)), Some(1));
    assert_eq!(pictures.kept_or(60, "a", || Some(2)), Some(1), "a kept picture is not drawn again");
    assert_eq!(pictures.kept_or(60, "b", || None), None);
    assert_eq!(pictures.len(), 1, "a picture that cannot be drawn is not kept");
    assert_eq!(pictures.kept_or(90, "b", || Some(3)), Some(3));
    assert_eq!((pictures.len(), pictures.get(60, &"a"), pictures.get(90, &"b")), (1, None, Some(&3)));
}

#[test]
fn a_sample_is_drawn_as_wide_as_the_tile() {
    let ctx = Context::default();
    let mut renderer = Renderer::new();
    let mut draw = |id: &str| sample_picture(&ctx, &mut renderer, decor::sample(Family::Background, id), decor::SAMPLE_WIDTH, 60, id.to_owned());
    let drawn = draw(decor::designs(Family::Background)[0].id).expect("a picture");
    assert_eq!(drawn.size()[0], 60);
    assert!(draw("no such design").is_none());
}
