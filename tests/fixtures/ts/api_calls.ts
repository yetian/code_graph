import axios from 'axios';

async function fetchItems() {
    const response = await axios.get("/api/v1/items");
    return response.data;
}

async function createItem(data) {
    await axios.post("/api/v1/items", data);
}

async function fetchItem(id) {
    const response = await axios.get(`/api/v1/items/${id}`);
    return response.data;
}

class ItemService {
    async deleteItem(id) {
        await axios.delete(`/api/v1/items/${id}`);
    }
}
