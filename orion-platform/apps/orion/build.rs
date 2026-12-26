fn main() {
    println!("cargo:rerun-if-changed=../../assets/brand/orion.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../assets/brand/orion.ico").set("ProductName", "Vortex-City").set("FileDescription", "Vortex-City runtime");
    resource.compile().expect("the icon resource could not be compiled");
}
