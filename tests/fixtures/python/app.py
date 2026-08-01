from fastapi import FastAPI

app = FastAPI()

@app.get("/api/v1/items")
async def get_items():
    pass

@app.post("/api/v1/items")
async def create_item():
    pass

@app.get("/api/v1/items/{item_id}")
async def get_item(item_id: int):
    pass

@app.delete("/api/v1/items/{item_id}")
async def delete_item(item_id: int):
    pass
