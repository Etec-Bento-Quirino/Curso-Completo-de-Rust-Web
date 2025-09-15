use wasm_bindgen::prelude::*;
use web_sys::console;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}

#[wasm_bindgen]
pub struct Calculator {
    value: f64,
    operation: String,
    previous_value: Option<f64>,
}

#[wasm_bindgen]
impl Calculator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Calculator {
        Calculator {
            value: 0.0,
            operation: String::new(),
            previous_value: None,
        }
    }

    #[wasm_bindgen(getter)]
    pub fn value(&self) -> f64 {
        self.value
    }

    #[wasm_bindgen]
    pub fn add_digit(&mut self, digit: u8) {
        if self.value == 0.0 && self.operation.is_empty() {
            self.value = digit as f64;
        } else {
            self.value = self.value * 10.0 + digit as f64;
        }
        console::log_1(&format!("Valor atual: {}", self.value).into());
    }

    #[wasm_bindgen]
    pub fn add_decimal(&mut self) {
        let value_str = self.value.to_string();
        if !value_str.contains('.') {
            // Simular adição de decimal (em uma implementação real, você manteria como string)
            console::log_1("Ponto decimal adicionado".into());
        }
    }

    #[wasm_bindgen]
    pub fn set_operation(&mut self, op: &str) {
        if !self.operation.is_empty() {
            self.calculate();
        }
        
        self.previous_value = Some(self.value);
        self.operation = op.to_string();
        self.value = 0.0;
        
        console::log_1(&format!("Operação definida: {}", op).into());
    }

    #[wasm_bindgen]
    pub fn calculate(&mut self) -> f64 {
        if let Some(prev) = self.previous_value {
            match self.operation.as_str() {
                "+" => self.value = prev + self.value,
                "-" => self.value = prev - self.value,
                "*" => self.value = prev * self.value,
                "/" => {
                    if self.value != 0.0 {
                        self.value = prev / self.value;
                    } else {
                        console::log_1("Erro: Divisão por zero!".into());
                        self.value = 0.0;
                    }
                }
                "^" => self.value = prev.powf(self.value),
                "√" => self.value = prev.sqrt(),
                _ => {}
            }
            
            self.operation.clear();
            self.previous_value = None;
        }
        
        console::log_1(&format!("Resultado: {}", self.value).into());
        self.value
    }

    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.value = 0.0;
        self.operation.clear();
        self.previous_value = None;
        console::log_1("Calculadora limpa".into());
    }

    #[wasm_bindgen]
    pub fn percentage(&mut self) {
        self.value = self.value / 100.0;
        console::log_1(&format!("Percentual: {}", self.value).into());
    }

    #[wasm_bindgen]
    pub fn toggle_sign(&mut self) {
        self.value = -self.value;
        console::log_1(&format!("Sinal alterado: {}", self.value).into());
    }
}

#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

#[wasm_bindgen]
pub fn fibonacci_optimized(n: u32) -> u32 {
    if n <= 1 {
        return n;
    }
    
    let mut a = 0;
    let mut b = 1;
    
    for _ in 2..=n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    
    b
}

#[wasm_bindgen]
pub fn prime_check(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    
    if n == 2 {
        return true;
    }
    
    if n % 2 == 0 {
        return false;
    }
    
    let mut i = 3;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 2;
    }
    
    true
}

#[wasm_bindgen]
pub fn factorial(n: u32) -> u32 {
    match n {
        0 | 1 => 1,
        _ => n * factorial(n - 1),
    }
}

#[wasm_bindgen]
pub fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

#[wasm_bindgen]
pub fn lcm(a: u32, b: u32) -> u32 {
    (a * b) / gcd(a, b)
}

#[wasm_bindgen]
pub fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    
    for i in 0..len / 2 {
        if chars[i] != chars[len - 1 - i] {
            return false;
        }
    }
    
    true
}

#[wasm_bindgen]
pub fn bubble_sort(mut arr: Vec<i32>) -> Vec<i32> {
    let n = arr.len();
    
    for i in 0..n {
        for j in 0..n - 1 - i {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
    
    arr
}

#[wasm_bindgen]
pub fn binary_search(arr: Vec<i32>, target: i32) -> i32 {
    let mut left = 0;
    let mut right = arr.len() as i32 - 1;
    
    while left <= right {
        let mid = (left + right) / 2;
        
        if arr[mid as usize] == target {
            return mid;
        } else if arr[mid as usize] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }
    
    -1
}

#[wasm_bindgen]
pub fn benchmark_fibonacci(n: u32, iterations: u32) -> f64 {
    let start = js_sys::Date::now();
    
    for _ in 0..iterations {
        fibonacci_optimized(n);
    }
    
    let end = js_sys::Date::now();
    end - start
}

#[wasm_bindgen]
pub fn benchmark_sort(size: u32, iterations: u32) -> f64 {
    let mut total_time = 0.0;
    
    for _ in 0..iterations {
        let mut arr: Vec<i32> = (0..size as i32).rev().collect();
        
        let start = js_sys::Date::now();
        bubble_sort(arr);
        let end = js_sys::Date::now();
        
        total_time += end - start;
    }
    
    total_time / iterations as f64
}

// Função utilitária para demonstrar interoperação com JavaScript
#[wasm_bindgen]
pub fn process_data(data: &str) -> String {
    let processed = data
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                c.to_ascii_uppercase()
            } else {
                c
            }
        })
        .collect::<String>();
    
    format!("Processado: {}", processed)
}

#[wasm_bindgen(start)]
pub fn main() {
    console::log_1("Calculadora WASM carregada!".into());
    
    // Exemplo de uso
    let mut calc = Calculator::new();
    calc.add_digit(1);
    calc.add_digit(2);
    calc.add_digit(3);
    
    console::log_1(&format!("Valor inicial: {}", calc.value()).into());
}
