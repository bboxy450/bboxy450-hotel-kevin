// Hotel Kevin • https://github.com/bboxy450/bboxy450-hotel-kevin
// Keep origin and credit reuse. https://github.com/bboxy450/bboxy450-hotel-kevin/blob/main/ATTRIBUTION.md
// Follow the same trip as Trip.tla, exercising the real Game::tick at each edge.
include!("kevin.rs");

fn explore(mut g: Game, refund: bool, edges: &mut usize) -> bool {
    if g.shot < 0 || g.hearts == 4 {
        let lost = g.shot < 0;
        let room = g.room;
        let end = g.shot;
        for _ in 0..40 {
            g.tick(0.05, 0);
        }
        if g.shot != end {
            return false;
        }
        if refund && lost {
            g.shot = 1;
        } // Broken control permits another shot after a leak.
        g.tick(0.05, -1);
        return g.room == -room && g.turn == 0 && g.hearts == 0 && g.shot == 0;
    }
    // Every timing choice reduces to which side was covered at the two samples.
    for side in [-1, 1] {
        if g.turn < 2 && g.side != side {
            continue;
        }
        for initial in [-1, 1] {
            for last in [-1, 1] {
                let mut n = g;
                n.side = side;
                for _ in 0..8 {
                    n.tick(0.05, initial);
                }
                n.tick(0.05, last);
                for _ in 0..40 {
                    if n.shot == 0 {
                        n.tick(0.05, 0);
                    }
                }
                *edges += 1;
                assert_eq!(n.early, if initial == side { 1 } else { -1 });
                let safe = last == side;
                if n.room != g.room
                    || n.shot != if safe { 1 } else { -1 }
                    || n.hearts != if safe { g.hearts + 1 } else { 0 }
                {
                    return false;
                }
                if safe && n.hearts < 4 {
                    for _ in 0..20 {
                        if n.shot != 0 {
                            n.tick(0.05, 0);
                        }
                    }
                    assert_eq!(n.turn, g.turn + 1);
                    assert_eq!(n.shot, 0);
                }
                if !explore(n, refund, edges) {
                    return false;
                }
            }
        }
    }
    true
}
fn main() {
    let mut edges = 0;
    for room in [-1, 1] {
        let g = Game {
            room,
            side: room,
            ..Game::new()
        };
        assert!(explore(g, false, &mut edges));
        assert!(!explore(g, true, &mut 0), "refund control survived");
    }
    assert_eq!(edges, 344);
    println!("{edges} trip edges, both rooms, refund control rejected");
}
