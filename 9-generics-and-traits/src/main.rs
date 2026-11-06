use std::collections::HashMap;
use std::hash::Hasher;
use std::ops::Deref;

struct Gun {
    range: u32,
}
struct Grenade {
    timeDelay: f32,
}
enum Weapons {
    GunType(Gun),
    GrenadeType(Grenade),
}

trait Weapon {
    fn fire(&self) -> String;
}

impl Weapon for Gun {
    fn fire(&self) -> String {
        return format!("fire gun with range: {}", self.range);
    }
}

impl Weapon for Grenade {
    fn fire(&self) -> String {
        return format!("fire grenade with time delay: {}", self.timeDelay);
    }
}

// can create a function that accepts a generic object with a trait like this:
// Note: need + ?Sized only because using Box<dyn Weapon>.
fn fire_the_weapon_full<T: Weapon + ?Sized>(weapon: &T) {
    println!("firing the weapon with the full format: {}", weapon.fire());
}

// Can also expain it with the "where" keyword if it makes it easier to read:
fn fire_the_weapon_full_with_where<T>(weapon: &T)
where
    T: Weapon + ?Sized,
{
    println!("firing the weapon with the full format: {}", weapon.fire());
}

// syntax sugar to pass a Box<dyn Weapon> type.
fn fire_the_weapon_simple(weapon: &dyn Weapon) {
    println!("firing the weapon with the simple: {}", weapon.fire());
}

// normal syntax sugar if just passing a generic object with the Weapon trait.
fn fire_the_weapon_simple_normal(weapon: &impl Weapon) {
    println!("firing the weapon with the simple: {}", weapon.fire());
}

fn main() {
    // first approach - the easiest way.
    // When you know all the types in a vector you can define a enum with all the types.
    // simular to a union in C++.
    let inventory = vec![
        Weapons::GunType(Gun { range: 100 }),
        Weapons::GrenadeType(Grenade { timeDelay: 2.5 }),
    ];

    // However to call functions for each item in the vector you will need to check the type first:
    for weapon in &inventory {
        match weapon {
            Weapons::GunType(gun) => println!("gun range is: {}", gun.range),
            Weapons::GrenadeType(grenade) => {
                println!("grenade time delay is: {}", grenade.timeDelay)
            }
        }
    }

    // second approach - use generics. Can add traits to ensure all items meet a standard interface
    let inventory: Vec<Box<dyn Weapon>> = vec![
        Box::new(Gun { range: 100 }),
        Box::new(Grenade { timeDelay: 2.5 }),
    ];
    for weapon in &inventory {
        // can call the function directly
        println!("firing the weapon: {}", weapon.fire());

        // or from a function:
        fire_the_weapon_full(weapon.as_ref());

        fire_the_weapon_simple(weapon.as_ref());
    }
}
