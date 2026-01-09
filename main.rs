```rust
// 定义一个结构体 Person
struct Person {
      name: String,
      age: u32,
}

// 实现 Person 结构体，初始化一个 person 实例
impl Person {
      fn new(name: String, age: u32) -> Person {
                Person { name, age }
      }

    // 一个方法来展示信息
    fn display(&self) {
              println!("Name: {}, Age: {}", self.name, self.age);
    }
}

fn main() {
      // 创建一个 Person 实例
    let person = Person::new("Alice".to_string(), 30);

    // 展示 person 信息
    person.display();

    // 创建另一个 Person 实例
    let person2 = Person::new("Bob".to_string(), 25);

    // 展示 person2 信息
    person2.display();
}
```
