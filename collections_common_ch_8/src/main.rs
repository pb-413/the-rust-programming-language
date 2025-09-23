// 8.1 Storing lists of values with Vectors.

fn vectors_guide() {
    //Creation
    let _v: Vec<i32> = Vec::new();

    let _v = vec![1, 2, 3];

    // Updating
    let mut v = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);

    //Reading
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2]; //Panic if index out of bound.
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2); //No panic if out of bound.
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    // Reading - Reminder re borrowing
    // let mut v = vec![1, 2, 3, 4, 5];

    // let first = &v[0];

    // v.push(6); // This fails because when we grow a vector, we can't have a mutable reference to an item in it.

    // println!("The first element is: {first}");

    // Iteration
    let v = vec![100, 32, 57];
    for i in &v {
        println!("{i}");
    }
    let mut v = vec![100, 32, 42];
    for i in &mut v {
        *i += 50
    }

    // Using an Enum to store multiple types (because you know the set of types before run time)
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
}

// 8.2 Storing UTF-8 Encoded Text with Strings.

fn strings_guide() {
    // Creation
    let mut s = String::new();

    let data = "content";
    let s = data.to_string();

    // The following are logically similar.
    // Choosing between them is a matter of
    // readability/style-preference.
    let s = "initial contents".to_string();
    let s = String::from("initial contents");

    // UTF-8 Encoding enables encoded values
    let hello = String::from("Hello");
    let hello = String::from("こんにちは");
    let hello = String::from("Hola");
    let hello = String::from("السلام عليكم");

    // Updating
    let mut s1 = String::from("foo");
    let s2 = "bar";
    s1.push_str(s2); // function does not take ownership
    println!("s2 is {s2}"); // so s2 is still available here

    let mut s = String::from("lo");
    s.push('l');

    // Concatenation
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // note s1 has been moved here and can no longer be used
                       // signature of add:
                       // fn add(self, s: &str) -> String {

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    // let s = s1 + "-" + &s2 + "-" + &s3; // getting to be a little much
    // For multiple strings, try the format! macro
    let s = format!("{s1}-{s2}-{s3}");

    // Indexing into Strings
    let s1 = String::from("hi");
    // let h = s1[0];
    // error: the type `str` cannot be indexed by `{integer}`
    // string indices are ranges of `usize`

    // A UTF-8 encoded string contains bytes
    // Sometimes, a character in the string needs
    // more than one byte to represent it.
    // If we allowed integer indexes, some results wouldn't make sense.

    let hello = "Здравствуйте";

    let s = &hello[0..4]; // valid; grabs "Зд"
                          // let s = &hello[0..1]
                          // would crash your program!

    // Be explicit: as for chars or bytes
    for c in "Зд".chars() {
        println!("{c}"); // Unicode scalar values
    }
    for b in "Зд".bytes() {
        println!("{b}"); // bytes
    }
    // Graphine clusters are not supported by the standard lib
    // Check out the docs for support like `contains` and `replace`
    // to help you work with Strings!
}

// 8.3 Storing Keys with Associated Values in Hash Maps

fn hash_maps_guide() {
    // Creation
    use std::collections::HashMap;

    let mut scores = HashMap::new();
    scores.insert(String::from("Yellow"), 50);
    scores.insert(String::from("Blue"), 10);

    // Reading / Accessing
    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
    println!("The {team_name} has a score of {score}");

    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // Ownership
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are invalid at this point, try using them and
    // see what compiler error you get!
    // println!("Created hashmap with key {field_name} and value {field_value}"); // value borrowed here after move

    // Updating
    // Update - Overwrite/Replace
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25);
    println!("{scores:?}"); // 25

    // Update - Insert, but don't replace
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);

    println!("{scores:?}"); //Y:50, B:10

    // Update - Combine values
    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1; //de-reference the borrow to get (and edit) underlying value
    }

    println!("{map:?}");
}

fn main() {
    // println!("Hello, world!");
    // vectors_guide();
    // strings_guide();
    hash_maps_guide();
}
