const THRESHOLD: i32 = 10;

fn main() {
    let x: i32 = 10;
    let y: f64 = 1.2;
    let z = 3; // 타입 추론

    // x = 11; // cannot assign twice to immutable variable

    // 화면에 출력하는 함수, 끝에 세미콜론
    println!("Hello, world!");

    let mut mutable: i32 = 10;
    println!("mutable= {}", mutable);
    mutable = 11;

    // 상수는 타입 명시
    const SCREAMING_SNAKE_CASE: i32 = 1;

    println!("x = {}, y = {}, z = {}", x, y, z);
    println!("SCREAMING_SNAKE_CASE= {}", SCREAMING_SNAKE_CASE);
    println!("mutable= {}", mutable);

    let x: f64 = 2.0; // shadowing 변수를 재선언 할. 타입 변경 가능
    println!("x = {}", x);

    let x = y as i32; // 타입 케스팅
    println!("x = {}", x);

    println!("{}", THRESHOLD);
    println!("{}", is_big(5));

    println!("{}", add(x, z));
    let result = swap(x, z);
    println!("{}", result.0);
    println!("{}", result.1);

    do_nothing();
    me_too();

    // 클로져 함수
    let my_func = |x| x + 1;
    println!("{}", my_func(3));

    // 클로져 함수 타입 명시
    // 클로져 함수는 자기 자신을 호출할 수 없음
    let my_func2 = |mut x: i32| {
        x = x + 1;
        println!("in my func2 {}", x);
        return x;
    };
    println!("{}", my_func2(4));

    if_else();
    if_else2();

    let password = 1234;
    let result = check_password(password);
    println!("Result: {}", result);

    for_range();
    while_loop();
    loop_loop();
    match_function();

    ownership1();
}

fn ownership1() {
    let x: String = String::from("Hello");
    let y: &str = "Hello";
    dummy(y.to_string());

    println!("{}", x);
    println!("{}", y);
}

fn dummy(x: String) {
    println!("{}", x);
}

fn is_big(n: i32) -> bool {
    n > THRESHOLD
}

fn add(num1: i32, num2: i32) -> i32 {
    return num1 + num2;
}

// 여러 값을 return 하는 함수
fn swap(num1: i32, num2: i32) -> (i32, i32) {
    return (num2, num1);
}

// 아무 일도 안하는 함수
fn do_nothing() -> () {
    return ();
}

fn me_too() {}

fn if_else() {
    let x = 10.0;
    let y = 11;

    // 크기 비교할 떄 같은 타입이어야 비교 가능
    if x < y as f64 {
        println!("x is less than y")
    } else if x == y as f64 {
        println!("x is equal to y")
    } else {
        println!("x is not less than y")
    }
}

fn if_else2() {
    let x = 10.0;
    let y = 11;

    // result 에 값 즉시 할당
    let result = if x < y as f64 {
        "x is less than y" // 여기가 모두 동일 타입
    } else if x == y as f64 {
        "x is equal to y" // 여기가 모두 동일 타입
    } else {
        "x is not less than y" // 여기가 모두 동일 타입
    };

    println!("{}", result);
}

fn check_password(password: i32) -> bool {
    if password == 1234 {
        true
    } else {
        false
    }
}

fn for_range() {
    println!("for_range");
    let num_range = 6..10;
    let num_range2 = 6..=10;
    for i in num_range {
        print!("{},", i);
    }
    for i in num_range2 {
        print!("{},", i);
    }
}

fn while_loop() {
    println!("while_loop");
    let mut x = 0;
    while x < 5 {
        print!("{},", x);
        x += 1; // no incremental operator: x++
    }
}

fn loop_loop() {
    let mut x = 0;

    loop {
        x += 1;
        println!("{}", x);
        if x > 5 {
            break;
        }
    }
}

fn match_function() {
    let name = "John";
    match name {
        "John" => println!("Hello John!"),
        "Marry" => println!("Hello Marry!"),
        _ => println!("Hello strager!"),
    }
}
