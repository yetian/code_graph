package main

import "github.com/gin-gonic/gin"

func SetupRoutes(r *gin.Engine) {
    r.GET("/api/v1/items", getItems)
    r.POST("/api/v1/items", createItem)
    r.GET("/api/v1/items/:id", getItem)
    r.DELETE("/api/v1/items/:id", deleteItem)
}
