Rails.application.routes.draw do
  namespace :api, format: "json" do
    namespace :v1 do
      resources :items, only: [:index, :show]
      get "plain", to: "items#index"
      get "feed", to: "items#feed", format: "rss"
      get "loose", to: "items#feed", format: :xml
      get "strict", to: "items#feed", format: false
      get "inherits", to: "items#feed", format: nil
      get "links", to: "items#links"
    end
  end
  scope "both", defaults: { format: "xml" }, format: "json" do
    get "feed", to: "items#feed", as: :both_feed
  end
end
