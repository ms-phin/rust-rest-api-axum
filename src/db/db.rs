// use mongodb::{
//     bson::doc, 
//     options::{ClientOptions, ServerApi, ServerApiVersion}, 
//     Client
// };
// //GAX%xx-hFD_d5Nr
// pub async fn get_client() -> mongodb::error::Result<Client> {
//   let mut client_options =
//     ClientOptions::parse("mongodb+srv://gezatueyoel_db_user:<db_password>@cluster0.daotgbg.mongodb.net/?retryWrites=true&w=majority")
//       .await?;

//   // Set API version
//   let server_api = ServerApi::builder().version(ServerApiVersion::V1).build();
//   client_options.server_api = Some(server_api);

//   // Create and return the client
//   Client::with_options(client_options)
// }

// // Connection test
// pub async fn test_connection() -> mongodb::error::Result<()> {
//   let client = get_client().await?;
  
//   client
//     .database("admin")
//     .run_command(doc! {"ping": 1})
//     .await?;
//   println!("Connected to MongoDB successfully!");

//   Ok(())
// }