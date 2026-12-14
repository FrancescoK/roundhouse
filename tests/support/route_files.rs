//! The app behind the extra route files contract: real-blog whose
//! application.rb appends `config/routes/**/*.rb` to the route paths, with
//! the files and controller in `route_files/`. Its Rails control is
//! `route_files/oracle.rb`.

use super::emit_and_run;

const ROUTES: &str = include_str!("route_files/routes.rb");
const API_V1: &str = include_str!("route_files/api_v1.rb");
const ZZ: &str = include_str!("route_files/zz.rb");
const ZZ_A: &str = include_str!("route_files/zz_a.rb");
const CONTROLLER: &str = include_str!("route_files/controller.rb");
const API_CONTROLLER: &str = include_str!("route_files/api_controller.rb");
pub const EXPECTED: &str = include_str!("route_files/expected.json");

pub fn app() -> emit_and_run::Overlay {
    emit_and_run::real_blog()
        .edit(
            "config/application.rb",
            "  class Application < Rails::Application\n",
            "  class Application < Rails::Application\n    config.paths[\"config/routes.rb\"].concat(Dir[Rails.root.join(\"config/routes/**/*.rb\")])\n",
        )
        .edit("config/routes.rb", "  root \"articles#index\"\n", ROUTES)
        .write("config/routes/api/v1.rb", API_V1)
        .write("config/routes/zz.rb", ZZ)
        .write("config/routes/zz/a.rb", ZZ_A)
        .write("app/controllers/items_controller.rb", CONTROLLER)
        .write("app/controllers/api/v1/items_controller.rb", API_CONTROLLER)
}
