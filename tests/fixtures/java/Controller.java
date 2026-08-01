@RestController
@RequestMapping("/api/v1/items")
public class ItemController {

    @GetMapping
    public List<Item> getItems() { return null; }

    @PostMapping
    public Item createItem(@RequestBody Item item) { return null; }

    @GetMapping("/{id}")
    public Item getItem(@PathVariable Long id) { return null; }

    @DeleteMapping("/{id}")
    public void deleteItem(@PathVariable Long id) {}
}
