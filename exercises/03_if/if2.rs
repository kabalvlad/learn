// TODO: Fix the compiler error on this function.
fn picky_eater(food: &str) -> &str {
    if food == "strawberry" {
        return "Yummy!"
    } else if food == "potato" {
        return "I guess I can eat that."
    } else if food == "broccoli" {
        return "No thanks!"
    } else if food == "gummy bears" {
        return "No thanks!"
    } else if food == "literally anything" {
       return "No thanks!"
    } else {
        return "No thanks!"
    }
}