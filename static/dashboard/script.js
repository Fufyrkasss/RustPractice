const totalEquipment = document.querySelector("#totalEquipment");
const openRequests = document.querySelector("#openRequests");
const completedRequests = document.querySelector("#completedRequests");
const inProgressRequests = document.querySelector("#inProgressRequests");

async function loadDashboardStatistics() {
    try {
        const response = await fetch("/dashboard_statistics");

        if (!response.ok) {
            throw new Error("Не удалось загрузить статистику");
        }

        const statistics = await response.json();

        totalEquipment.textContent = statistics.total_equipment;
        openRequests.textContent = statistics.open_requests;
        completedRequests.textContent = statistics.completed_requests;
        inProgressRequests.textContent = statistics.in_progress_requests;

    } catch (error) {
        console.error("Dashboard statistics error:", error);

        totalEquipment.textContent = "—";
        openRequests.textContent = "—";
        completedRequests.textContent = "—";
        inProgressRequests.textContent = "—";
    }
}

document.querySelector("#logoutButton").addEventListener("click", async () => {
    try {
        const response = await fetch("/logout", {
            method: "POST"
        });

        if (response.ok) {
            window.location.href = "/log_in";
        }
    } catch (error) {
        console.error("Logout error:", error);
    }
});

loadDashboardStatistics();
lucide.createIcons();