// TODO: Define a new `Order` type.
//   It should keep track of three pieces of information: `product_name`, `quantity`, and `unit_price`.
//   The product name can't be empty and it can't be longer than 300 bytes.
//   The quantity must be strictly greater than zero.
//   The unit price is in cents and must be strictly greater than zero.
//   Order must include a method named `total` that returns the total price of the order.
//   Order must provide setters and getters for each field.
//
// Tests are located in a different place this time—in the `tests` folder.
// The `tests` folder is a special location for `cargo`. It's where it looks for **integration tests**.
// Integration here has a very specific meaning: they test **the public API** of your project.
// You'll need to pay attention to the visibility of your types and methods; integration
// tests can't access private or `pub(crate)` items.
pub struct Order {
  product_name: String,
  quantity: usize,
  unit_price: usize,
}

impl Order {
  pub fn new(product_name: String, quantity: usize, unit_price: usize) -> Order{
  
  if product_name.is_empty() || product_name.len() > 300{
    panic!("name error")
  }
  if quantity <= 0{
    panic!("qunaitty must be greater then zero")
  }
  if unit_price <= 0{
    panic!("qunaitty must be greater then zero")
  }
  
  

  Order { product_name, quantity, unit_price }

  }

  pub fn total(&self) -> usize {
    self.quantity*self.unit_price
  }

  pub fn product_name(&self) -> &String {
    &self.product_name
  }

  pub fn set_product_name(&mut self, new_name: String) -> () {
    if new_name.is_empty() || new_name.len() > 300{
    panic!("name error")
  }
    self.product_name = new_name;
  }

  pub fn quantity(&self) -> &usize {
    &self.quantity 
  }

  pub fn set_quantity(&mut self, new_qunatity: usize) -> () {
  if new_qunatity <= 0{
    panic!("qunaitty must be greater then zero")
  }
  
    self.quantity = new_qunatity;
  }

  pub fn unit_price(&self) -> &usize {
    &self.unit_price
  }

  pub fn set_unit_price (&mut self, new_unit_price: usize) -> () {
      if new_unit_price <= 0{
    panic!("qunaitty must be greater then zero")
  }
  
    self.unit_price = new_unit_price;
  }



}