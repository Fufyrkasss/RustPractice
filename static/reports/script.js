const statusStatistics = document.getElementById("statusStatistics");
const popularReasons = document.getElementById("popularReasons");
const logoutButton = document.getElementById("logoutButton");

const statusNames = {
    done: "Выполнено",
    undone: "Ожидает",
    "in progress": "В работе"
};

const statusColors = {
    done: "green",
    undone: "purple",
    "in progress": "orange"
};

function createEmptyMessage(container, message) {
    container.replaceChildren();

    const item = document.createElement("div");
    item.className = "report-item";
    item.textContent = message;

    container.appendChild(item);
}

async function loadStatusStatistics() {
    const response = await fetch("/get_status_percentile");

    if (!response.ok) {
        throw new Error("Не удалось загрузить статистику заявок");
    }

    const statistics = await response.json();

    statusStatistics.replaceChildren();

    if (statistics.length === 0) {
        createEmptyMessage(statusStatistics, "Нет данных");
        return;
    }

    for (const [name, count, percentage] of statistics) {
        const item = document.createElement("div");
        item.className = "report-item";

        const marker = document.createElement("span");
        marker.className = `marker ${statusColors[name] || "orange"}`;

        const text = document.createElement("span");
        text.textContent =
            `${statusNames[name] || name} — ${percentage}% (${count})`;

        item.append(marker, text);
        statusStatistics.appendChild(item);
    }
}

async function loadPopularReasons() {
    const response = await fetch("/get_popular_reasons");

    if (!response.ok) {
        throw new Error("Не удалось загрузить популярные причины");
    }

    const reasons = await response.json();

    popularReasons.replaceChildren();

    if (reasons.length === 0) {
        createEmptyMessage(popularReasons, "Нет данных");
        return;
    }

    for (const [reason, count, percentage] of reasons) {
        const item = document.createElement("div");
        item.className = "report-item";

        const text = document.createElement("span");
        text.textContent = `${reason} — ${percentage}% (${count})`;

        item.appendChild(text);
        popularReasons.appendChild(item);
    }
}

async function logout() {
    try {
        const response = await fetch("/logout", {
            method: "POST"
        });

        if (!response.ok) {
            throw new Error("Не удалось выйти из аккаунта");
        }

        window.location.href = "/log_in";
    } catch (error) {
        console.error(error);
        alert("Не удалось выполнить выход");
    }
}

async function init() {
    try {
        await Promise.all([
            loadStatusStatistics(),
            loadPopularReasons()
        ]);
    } catch (error) {
        console.error(error);

        createEmptyMessage(
            statusStatistics,
            "Не удалось загрузить статистику"
        );

        createEmptyMessage(
            popularReasons,
            "Не удалось загрузить причины"
        );
    }
}

logoutButton.addEventListener("click", logout);

init();
lucide.createIcons();