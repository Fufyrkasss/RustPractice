const loginForm = document.querySelector("#loginForm");

loginForm.addEventListener("submit", async (event) => {
    event.preventDefault();

    const errorElement = document.querySelector("#loginError");
    errorElement.textContent = "";

    const data = {
        name: document.querySelector("#loginName").value,
        password: document.querySelector("#loginPassword").value
    };

    try {
        const response = await fetch("/login", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify(data)
        });

        const result = await response.json();

        if (!response.ok || result.error) {
            errorElement.textContent = result.error || "Login failed";
            return;
        }

        window.location.href = "/dashboard";
    } catch {
        errorElement.textContent = "Server connection error";
    }
});