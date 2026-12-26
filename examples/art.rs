use petworld::element::Element;
use petworld::pet::Mood;
use petworld::ui::art;

fn main() {
    petworld::ui::fmt::set_color(false);
    println!("0123456789012345678901234");
    for stage in 2..=5 {
        println!("--- стадия {} ---", stage);
        for line in art::sprite_for(Element::Fire, stage, Mood::Happy, false, false) {
            println!("{}", line);
        }
    }
    println!("--- яйцо ---");
    for line in art::egg_sprite(true) {
        println!("{}", line);
    }
}
