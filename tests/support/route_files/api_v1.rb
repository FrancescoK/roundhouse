Rails.application.routes.draw do
  namespace :api, format: "json" do
    namespace :v1 do
      resources :items, only: [:index, :show]
      get "plain", to: "items#index"
      get "feed", to: "items#feed", format: "rss"
      get "links", to: "items#links"
    end
  end
end
