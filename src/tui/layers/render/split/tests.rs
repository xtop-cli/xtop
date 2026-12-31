use super::allocate;
use xtop_layer_api::scene::{SceneNode, Size, SplitChild};

fn child(size: Size, min: Option<u16>, max: Option<u16>) -> SplitChild {
    SplitChild {
        size,
        min,
        max,
        node: SceneNode::default(),
    }
}

#[test]
fn fixed_percent_fill_and_constraints_allocate_exactly() {
    let children = vec![
        child(Size::Fixed(5), None, None),
        child(Size::Percent(50), Some(2), Some(20)),
        child(Size::Fill, Some(3), Some(30)),
    ];
    let lengths = allocate(&children, 40);
    assert_eq!(lengths.iter().sum::<u16>(), 40);
    assert_eq!(lengths[0], 5);
    assert_eq!(lengths[1], 20);
    assert_eq!(lengths[2], 15);
    assert_eq!(allocate(&[], 10), Vec::<u16>::new());
    assert_eq!(allocate(&children, 0), vec![0, 0, 0]);
}
