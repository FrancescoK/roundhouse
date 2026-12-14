  root "articles#index"
  ITEM_ID = /\d+/
  get "dup", to: "items#first"
