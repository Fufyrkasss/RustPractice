
const registerForm = document.querySelector("#registerForm");

registerForm.addEventListener("submit", async (event) => {
    event.preventDefault();

    const errorElement = document.querySelector("#registerError");
    errorElement.textContent = "";

    const data = {
        name: document.querySelector("#registerName").value,
        email: document.querySelector("#registerEmail").value,
        password: document.querySelector("#registerPassword").value
    };

    try {
        const response = await fetch("/register", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify(data)
        });

        const result = await response.json();

        if (!response.ok || result.error) {
            errorElement.textContent = result.error || "Registration failed";
            return;
        }

        window.location.href = "/dashboard";
    } catch {
        errorElement.textContent = "Server connection error";
    }
});