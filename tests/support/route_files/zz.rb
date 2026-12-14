Rails.application.routes.draw do
  get "dup", to: "items#third"
  get "order", to: "items#third"
end
