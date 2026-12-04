fn main() {
  // cortex-m-rt's linker script; embassy-stm32's "memory-x" feature supplies memory.x.
  println!("cargo:rustc-link-arg-bins=--nmagic");
  println!("cargo:rustc-link-arg-bins=-Tlink.x");
}
