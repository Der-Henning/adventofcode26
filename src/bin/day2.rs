use std::time::Instant;

const WAYPOINTS: &str = "roygbv";

fn main() {
    let start = Instant::now();
    let result = day2_1(INPUT);
    println!("Result 1: {} in {:?}", result, start.elapsed());

    let start = Instant::now();
    let result = day2_2(INPUT);
    println!("Result 2: {} in {:?}", result, start.elapsed());
}

fn day2_1(input: &str) -> usize {
    let mut distance = 0;

    let mut position = 1;
    for c in input.chars() {
        let i = WAYPOINTS
            .chars()
            .position(|w| w == c)
            .expect("Invalid command")
            + 1;
        if i > position {
            distance += i - position;
        } else if i == position {
            distance += WAYPOINTS.len();
        } else {
            distance += WAYPOINTS.len() - position + i;
        }
        position = i;
    }

    distance
}

fn day2_2(input: &str) -> usize {
    let mut s: Vec<char> = input.chars().into_iter().collect();
    s.sort_unstable_by_key(|c| match c {
        'r' => 0,
        _ => {
            WAYPOINTS.len()
                - WAYPOINTS
                    .chars()
                    .position(|w| w == *c)
                    .expect("Invalid command")
        }
    });
    let x = String::from_iter(s);
    day2_1(&x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day2_1_example_1() {
        let result = day2_1("obbvb");
        assert_eq!(result, 16);
    }
    #[test]
    fn day2_1_example_2() {
        let result = day2_1("roygbv");
        assert_eq!(result, 11);
    }
    #[test]
    fn day2_1_example_3() {
        let result = day2_1("vbgyor");
        assert_eq!(result, 30);
    }
    #[test]
    fn day2_1_example_4() {
        let result = day2_1("vvvvvv");
        assert_eq!(result, 35);
    }
    #[test]
    fn day2_1_test() {
        let result = day2_1(&INPUT);
        assert_eq!(result, 3969);
    }

    #[test]
    fn day2_2_example_1() {
        let result = day2_2("rybryb");
        assert_eq!(result, 32);
    }
    #[test]
    fn day2_2_example_2() {
        let result = day2_2("vrvbvg");
        assert_eq!(result, 33);
    }
    #[test]
    fn day2_2_example_3() {
        let result = day2_2("groovyyoyo");
        assert_eq!(result, 55);
    }
    #[test]
    fn day2_2_example_4() {
        let result = day2_2("roygbvroygbvroygbv");
        assert_eq!(result, 103);
    }
    #[test]
    fn day2_2_test() {
        let result = day2_2(&INPUT);
        assert_eq!(result, 6463);
    }
}

const INPUT: &str = "rgoogrovyrvrrgyorvrrgroryorvyvrrovyroggoogogoygrovyyogyoovogrvrorogyrogggygooyvvvgygvvygoogoorvoroyovorryorrryryvyygrvrvgrrgoyrgooyovvgggvyrrgoyrrgyvvryrgvyovryogrryrrovyrvoyroovrvgorygyyrgggooggyrryyyygovvoyoyrroryvoorygvgvrryyggrrrvggoovrovyyvgrrygvvygoyyygooyyrroyoyoogggyggyvryvyoggyryvrgoygrogyovvrryyrogrgyvyvoggyryyggyyyryvrgoyvyoygryygorgogygooyrrvggryyyvrrryogvyrgvyggyvyorggoygorrovyyryyyyrogryygvyyvggyvygyogyryoyvggrryorovyyvroyygvgvgryrygggyyyyvggogvgovrovoggvrgyogyvorvroroorrrrrrvryyyyoyvgrgoooggggogryyygrororyvygoorvvyoygyygoyvyygryryvvoooyorrgyovroyorygrrrgrooyooryvyyoogovyyvgrgyyryoroyrgryggvrvyygvggroggyyyrgyovooogyoogvgrroroogyvyryrrgrvoggoryygvvrooorvgyryyvrrrorvgvrygyoogvygyoooryoooyrogoyyovgvrryrgrgyggoygryyoyrggrvgrvyyyggvvrgrvvorvyoyrrooyooooyyoygryrrrgogoggorroovyggyvyygggyggoygovyyyogryyoyvrgyygyoooryyorygrvyvgyyoygyyyyyyovygoyrvygyyvvvvrgyorgyrvrgyryyyoovogggovvyvorrgrogrgorgvgyvygvgggogyrgrrvvyyrvgorgyvorgyryggvgoyvooygrvyrrvrrrvyvyovvyyvoyygyrryrororgrgorvyryoyryryrgyyrgyyyyryovygrrogyovrygyovggygrrvryrovyygrgvyrvgyrorrggvrgovyyoyvogryvg";
