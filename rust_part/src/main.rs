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
    ownership2();
    ownership3();

    closure1();
    closure2();

    vector1();
    vector2();

    array1();
    array2();
}

fn vector1() {
    let mut vec1: Vec<i32> = Vec::from([1, 2, 3]);
    let num = vec1[0]; // 벡터 원소에 접근
    println!("vector1: {}", num);
    vec1.push(5); // 벡터에 요소 추가
    vec1.push(6);
    println!("vector1: {:?}", vec1);
}

fn vector2() {
    let mut vec1: Vec<i32> = Vec::from([1, 2]);
    /*
    아래 unwrap()은 마치 **"내용물이 확실히 들어있을 테니, 묻지도 따지지도 말고 그냥 꺼내줘!"**라고 컴퓨터에게 요청하는 명령 입니다.
    pop() 은 Option<i32> 를 반환합니다. 값이 존재할 수도 있고 없을 수도 있는 상태입니다.
    실무에서는 unwrap() 사용을 지양해야 합니다. unwrap() 사용 시 벡터가 비어있으면 프로그램은 패닉 상태가 되어 즉시 종료됩니다.
    */
    let val = vec1.pop().unwrap(); // 마지막 요소가 pop 된다.

    println!("vector2: {:?}", val);
    println!("vector2: {:?}", vec1); // 마지막 요소가 제거된 상태

    // Some 은
    let val2: Option<i32> = vec1.pop();
    if let Some(maybe_int) = val2 {
        println!("vector2: 값이 존재함. {}", maybe_int);
    } else {
        println!("vecnto2: 값이 없음");
    }
}

// Some 은 아래 상황과 같이 어떤 함수의 값이 존재할 수도 있고 없을 수도 있을 때 사용
// fn divide(numerator: f64, denominator: f64) -> Option<f64> {
//     if denominator == 0.0 {
//         None // 0으로 나눌 수 없으므로 비어있는 상태 반환
//     } else {
//         Some(numerator / denominator) // 결과값을 Some에 담아서 반환
//     }
// }

fn array1() {
    let months = ["jan", "feb"];
    println!("array1: {:?}", months);
}

fn array2() {
    let nums = [3; 5];
    println!("array2: {:?}", nums);

    let nums2 = [1, 2, 3, 4];

    // for 로 열거하기
    for i in 0..nums2.len() {
        println!("array2: {}", nums2[i]);
    }
}

fn closure1() {
    let multiplier = 5;

    // 불변 소유권 대여. 클로져 내부에서 'multiplier' 사용 가능
    let func = |x: i32| -> i32 { x * multiplier };
    for i in 1..=5 {
        println!("closure1: {}", func(i))
    }
}

fn closure2() {
    let multiplier = 5;
    let mult = factory(multiplier);
    for i in 1..=3 {
        println!("closure2: {}", mult(i));
    }
}

fn factory(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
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

fn ownership2() {
    let x = String::from("Hello");
    dummy2(&x); // &x 는 x 의 레퍼런스입니다. 레퍼런스를 함수의 인자로 넘기면 소유권을 빌려줍니다
}

fn dummy2(y: &String) {
    // 빌린 소유권으로 값을 참조합니다.
    // return 하면 다시 x 로 소유권이 되돌아갑니다.
    println!("ownership2 dummy2: {}", y);
    // ownership returns to `x`
}

fn ownership3() {
    let mut x = String::from("Hello");
    let y = &mut x;
    //let z: = &mut x; // 가변 레퍼런스는 하나만 존재할 수 있습니다. compile error
    dummy3(y);

    println!("ownership3: {}", x);
}

fn dummy3(y: &mut String) {
    // y 는 가변 레퍼런스(&mut) 이기 때문에 변경이 가능합니다.
    y.push_str("World!");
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
