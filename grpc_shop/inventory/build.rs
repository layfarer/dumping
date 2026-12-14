fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Serde derives let JSON mode reuse the Protobuf message types
    tonic_prost_build::configure()
        .type_attribute("shop.v1.Product", "#[derive(serde::Serialize)]")
        .type_attribute("shop.v1.ListProductsResponse", "#[derive(serde::Serialize)]")
        .type_attribute("shop.v1.StockUpdate", "#[derive(serde::Serialize)]")
        .type_attribute("shop.v1.ReserveResponse", "#[derive(serde::Serialize)]")
        .type_attribute("shop.v1.ReserveRequest", "#[derive(serde::Deserialize)]")
        .compile_protos(&["../proto/shop.proto"], &["../proto"])?;
    Ok(())
}
