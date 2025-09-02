use plotters::prelude::*;
use rand::prelude::*;

const NUM_CREATURES: usize = 1_000;
const NUM_ROUNDS: usize = 10;

#[derive(Clone, Copy, PartialEq)]
enum Personality {
    SHARE,
    TAKE,
}

fn init_creatures() -> Vec<Personality> {
    let mut creatures = Vec::with_capacity(NUM_CREATURES);

    for _ in 0..NUM_CREATURES / 2 {
        creatures.push(Personality::SHARE);
    }
    for _ in 0..NUM_CREATURES / 2 {
        creatures.push(Personality::TAKE);
    }

    creatures
}

fn matchup(p1: Personality, p2: Personality) -> (u32, u32) {
    match p1 {
        Personality::SHARE => match p2 {
            Personality::SHARE => return (1, 1),
            Personality::TAKE => return (0, 2),
        },
        Personality::TAKE => match p2 {
            Personality::SHARE => return (2, 0),
            Personality::TAKE => return (0, 0),
        },
    }
}

fn main() {
    let mut creatures = init_creatures();
    let mut rng = rand::rng();
    rng.reseed().unwrap();

    let mut max_pop = NUM_CREATURES;

    let mut popuplation_data = Vec::new();

    for i in 0..NUM_ROUNDS {
        println!("processing round {i}");
        let amt_share = creatures
            .iter()
            .filter(|x| {
                match x {
                    Personality::SHARE => return true,
                    Personality::TAKE => return false,
                };
            })
            .count();
        let amt_take = creatures.len() - amt_share;

        popuplation_data.push((amt_share, amt_take));

        let mut next_creatures = Vec::new();

        while !creatures.is_empty() {
            let c1 = creatures.remove(rng.random_range(..creatures.len()));
            let c2 = creatures.remove(rng.random_range(..creatures.len()));

            let (c1_food, c2_food) = matchup(c1, c2);

            if c1_food == 1 && rng.random_bool(0.5) {
                next_creatures.push(c1);
                next_creatures.push(c1);
            }

            if c1_food == 2 {
                next_creatures.push(c1);
                next_creatures.push(c1);
            }

            if c2_food == 1 && rng.random_bool(0.5) {
                next_creatures.push(c2);
                next_creatures.push(c2);
            }

            if c2_food == 2 {
                next_creatures.push(c2);
                next_creatures.push(c2);
            }
        }

        if next_creatures.len() > max_pop {
            max_pop = next_creatures.len();
        }

        creatures = next_creatures;
    }

    let root_area = BitMapBackend::new("images/population.png", (800, 800))
        .into_drawing_area();

    root_area.fill(&WHITE).unwrap();

    let mut graph = ChartBuilder::on(&root_area)
        .set_label_area_size(LabelAreaPosition::Left, 40)
        .set_label_area_size(LabelAreaPosition::Bottom, 40)
        .build_cartesian_2d(0..NUM_ROUNDS, 0..max_pop)
        .unwrap();

    graph.configure_mesh().draw().unwrap();

    graph
        .draw_series(AreaSeries::new(
            (0..).zip(popuplation_data.iter().map(|x| x.1 + x.0)),
            0,
            &RED,
        ))
        .unwrap()
        .label("Take")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RED));

    graph
        .draw_series(AreaSeries::new(
            (0..).zip(popuplation_data.iter().map(|x| x.0)),
            0,
            &BLUE,
        ))
        .unwrap()
        .label("Share")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));

    graph
        .configure_series_labels()
        .border_style(&BLACK)
        .background_style(&WHITE.mix(0.6))
        .draw()
        .unwrap();
}
