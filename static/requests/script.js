const requestsList = document.getElementById("requestsList");
const statusFilter = document.getElementById("statusFilter");
const searchInput = document.getElementById("searchInput");

const openModalButton = document.getElementById("openModal");
const requestModal = document.getElementById("requestModal");
const closeModalButton = document.querySelector("#requestModal .modal-close");
const requestForm = document.getElementById("requestForm");
const equipmentSelect = document.getElementById("equipmentSelect");
const logoutButton = document.getElementById("logoutButton");

const detailsModal = document.getElementById("detailsModal");
const closeDetailsModal = document.getElementById("closeDetailsModal");

const detailPerformer = document.getElementById("detailPerformer");
const detailComment = document.getElementById("detailComment");
const performerField = document.getElementById("performerField");

const savePerformerButton = document.getElementById("savePerformer");
const saveCommentButton = document.getElementById("saveComment");

let requests = [];
let users = [];
let isAdmin = false;
let selectedRequest = null;

const statusOptions = [
    { id: 2, value: "undone", label: "Ожидает" },
    { id: 3, value: "in progress", label: "В работе" },
    { id: 1, value: "done", label: "Выполнено" }
];

const statusNames = {
    undone: "Ожидает",
    "in progress": "В работе",
    done: "Выполнено"
};

function getValue(value) {
    return value === null || value === undefined || value === ""
        ? "—"
        : value;
}

function getStatusName(status) {
    if (!status) return "";

    let value = status;

    if (typeof status === "object") {
        value = status.name ?? status.status ?? status.value ?? "";

        if (status.id !== undefined) {
            const found = statusOptions.find(
                item => item.id === Number(status.id)
            );

            if (found) return found.value;
        }
    }

    if (typeof value === "number" || /^\d+$/.test(String(value))) {
        const numericStatuses = {
            1: "done",
            2: "undone",
            3: "in progress"
        };

        return numericStatuses[Number(value)] || "";
    }

    value = String(value)
        .replace(/([a-z])([A-Z])/g, "$1 $2")
        .toLowerCase()
        .trim();

    const aliases = {
        "un done": "undone",
        undone: "undone",
        ожидает: "undone",
        ожидание: "undone",
        pending: "undone",
        waiting: "undone",
        "in progress": "in progress",
        "в работе": "in progress",
        done: "done",
        выполнено: "done",
        completed: "done"
    };

    return aliases[value] || value;
}

function getStatusId(status) {
    const name = getStatusName(status);
    return statusOptions.find(item => item.value === name)?.id;
}

function getStatusLabel(status) {
    const name = getStatusName(status);
    return statusNames[name] || name || "—";
}

function formatDate(date) {
    if (!date) return "—";

    const parsedDate = new Date(String(date).replace(" ", "T"));

    if (Number.isNaN(parsedDate.getTime())) return date;

    return parsedDate.toLocaleDateString("ru-RU");
}

async function loadUser() {
    const response = await fetch("/me");

    if (!response.ok) {
        throw new Error("Не удалось получить пользователя");
    }

    const user = await response.json();
    isAdmin = user.role === "admin";
}

async function loadUsers() {
    if (!isAdmin) {
        users = [];
        return;
    }

    const response = await fetch("/get_all_users");

    if (!response.ok) {
        throw new Error("Не удалось загрузить пользователей");
    }

    const data = await response.json();

    if (Array.isArray(data)) {
        users = data;
    } else if (Array.isArray(data.users)) {
        users = data.users;
    } else {
        console.error("Неизвестный формат ответа /get_all_users:", data);
        users = [];
    }
}

async function loadEquipment() {
    const response = await fetch("/get_all_equipment");

    if (!response.ok) {
        throw new Error("Не удалось загрузить оборудование");
    }

    const equipment = await response.json();

    equipmentSelect.innerHTML =
        '<option value="">Выберите оборудование</option>';

    for (const item of equipment) {
        const option = document.createElement("option");

        option.value = item.id;
        option.textContent =
            `${item.model} — кабинет ${item.room?.number ?? "—"}`;

        equipmentSelect.appendChild(option);
    }
}

async function loadRequests() {
    const response = await fetch("/get_all_requests");

    if (!response.ok) {
        throw new Error("Не удалось загрузить заявки");
    }

    requests = await response.json();
    renderRequests();
}

function createStatusSelect(request) {
    const select = document.createElement("select");
    select.className = "request-status";

    for (const status of statusOptions) {
        const option = document.createElement("option");

        option.value = status.id;
        option.textContent = status.label;

        select.appendChild(option);
    }

    select.value = String(getStatusId(request.status) ?? 2);

    select.addEventListener("change", async () => {
        const newStatusId = Number(select.value);
        select.disabled = true;

        const success = await updateRequestStatus(
            request.id,
            newStatusId
        );

        if (success) {
            const updatedStatus = statusOptions.find(
                item => item.id === newStatusId
            );

            request.status = {
                id: updatedStatus.id,
                name: updatedStatus.value
            };

            renderRequests();
        } else {
            select.disabled = false;
        }
    });

    return select;
}

async function updateRequestStatus(id, status) {
    try {
        const response = await fetch("/update_request_status", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({ id, status })
        });

        if (!response.ok) {
            throw new Error("Не удалось изменить статус");
        }

        return true;
    } catch (error) {
        console.error(error);
        alert("Не удалось изменить статус заявки");

        await loadRequests();

        return false;
    }
}

function createRequestRow(request) {
    const row = document.createElement("div");
    row.className = "request-row";

    const equipment = request.equipment || {};
    const room = equipment.room || {};

    const values = [
        request.id,
        getValue(equipment.model),
        getValue(room.number),
        getValue(request.reason)
    ];

    for (const value of values) {
        const cell = document.createElement("span");
        cell.textContent = value;
        row.appendChild(cell);
    }

    const statusCell = document.createElement("span");

    if (isAdmin) {
        statusCell.appendChild(createStatusSelect(request));
    } else {
        statusCell.textContent = getStatusLabel(request.status);
    }

    row.appendChild(statusCell);

    const dateCell = document.createElement("span");
    dateCell.textContent = formatDate(request.date);
    row.appendChild(dateCell);

    row.addEventListener("click", event => {
        if (event.target.closest(".request-status")) return;

        openDetails(request);
    });

    return row;
}

function renderRequests() {
    requestsList.replaceChildren();

    const search = searchInput.value.trim().toLowerCase();
    const selectedStatus = statusFilter.value;

    const filteredRequests = requests.filter(request => {
        const equipment = request.equipment || {};
        const room = equipment.room || {};

        const matchesStatus =
            selectedStatus === "all" ||
            getStatusName(request.status) === selectedStatus;

        const searchText = [
            request.id,
            equipment.model,
            room.number,
            request.reason,
            request.description,
            getStatusLabel(request.status)
        ].join(" ").toLowerCase();

        return matchesStatus && searchText.includes(search);
    });

    if (filteredRequests.length === 0) {
        const emptyMessage = document.createElement("div");

        emptyMessage.className = "empty-message";
        emptyMessage.textContent = "Заявки не найдены";

        requestsList.appendChild(emptyMessage);
        return;
    }

    for (const request of filteredRequests) {
        requestsList.appendChild(createRequestRow(request));
    }

    if (window.lucide) {
        lucide.createIcons();
    }
}

async function createRequest(event) {
    event.preventDefault();

    const formData = new FormData(requestForm);

    const payload = {
        equipment: Number(formData.get("equipment")),
        reason: formData.get("reason").trim(),
        description: formData.get("description").trim()
    };

    if (!payload.equipment || !payload.reason || !payload.description) {
        alert("Заполните все поля");
        return;
    }

    const submitButton = requestForm.querySelector(".modal-submit");
    submitButton.disabled = true;

    try {
        const response = await fetch("/create_request", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify(payload)
        });

        if (!response.ok) {
            throw new Error("Не удалось создать заявку");
        }

        requestForm.reset();
        closeModal();

        await loadRequests();
    } catch (error) {
        console.error(error);
        alert("Не удалось создать заявку");
    } finally {
        submitButton.disabled = false;
    }
}

function openModal() {
    requestModal.classList.add("active");
}

function closeModal() {
    requestModal.classList.remove("active");
}

function openDetails(request) {
    if (!Array.isArray(users)) {
        users = [];
    }

    selectedRequest = request;

    const equipment = request.equipment || {};
    const room = equipment.room || {};
    const performer = request.performer || {};

    document.getElementById("detailId").textContent =
        getValue(request.id);

    document.getElementById("detailEquipment").textContent =
        getValue(equipment.model);

    document.getElementById("detailRoom").textContent =
        getValue(room.number);

    document.getElementById("detailReason").textContent =
        getValue(request.reason);

    document.getElementById("detailDescription").textContent =
        getValue(request.description);

    document.getElementById("detailStatus").textContent =
        getStatusLabel(request.status);

    document.getElementById("detailDate").textContent =
        formatDate(request.date);

    detailComment.value = request.comment || "";

    if (isAdmin) {
        detailPerformer.replaceChildren();

        const emptyOption = document.createElement("option");
        emptyOption.value = "";
        emptyOption.textContent = "Не назначен";
        detailPerformer.appendChild(emptyOption);

        for (const user of users) {
            const option = document.createElement("option");

            option.value = user.id;
            option.textContent = user.name;

            detailPerformer.appendChild(option);
        }

        detailPerformer.value = performer.id
            ? String(performer.id)
            : "";

        detailPerformer.disabled = false;
        detailComment.disabled = false;

        performerField.hidden = false;
        savePerformerButton.hidden = false;
        saveCommentButton.hidden = false;
    } else {
        detailPerformer.replaceChildren();

        const option = document.createElement("option");
        option.value = "";
        option.textContent = performer.name || "Не назначен";
        detailPerformer.appendChild(option);

        detailPerformer.disabled = true;
        detailComment.disabled = true;

        performerField.hidden = true;
        savePerformerButton.hidden = true;
        saveCommentButton.hidden = true;
    }

    detailsModal.classList.add("active");
}

function closeDetails() {
    detailsModal.classList.remove("active");
    selectedRequest = null;
}

async function savePerformer() {
    if (!selectedRequest) return;

    const performerId = Number(detailPerformer.value);

    if (!performerId) {
        alert("Выберите исполнителя");
        return;
    }

    savePerformerButton.disabled = true;

    try {
        const response = await fetch("/update_request_performer", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                id: selectedRequest.id,
                performer_id: performerId
            })
        });

        if (!response.ok) {
            throw new Error("Не удалось изменить исполнителя");
        }

        selectedRequest.performer = users.find(
            user => user.id === performerId
        );

        alert("Исполнитель изменён");
    } catch (error) {
        console.error(error);
        alert("Не удалось изменить исполнителя");
    } finally {
        savePerformerButton.disabled = false;
    }
}

async function saveComment() {
    if (!selectedRequest) return;

    const comment = detailComment.value.trim();
    saveCommentButton.disabled = true;

    try {
        const response = await fetch("/update_request_comment", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                id: selectedRequest.id,
                comment
            })
        });

        if (!response.ok) {
            throw new Error("Не удалось сохранить комментарий");
        }

        selectedRequest.comment = comment;
        alert("Комментарий сохранён");
    } catch (error) {
        console.error(error);
        alert("Не удалось сохранить комментарий");
    } finally {
        saveCommentButton.disabled = false;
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

openModalButton.addEventListener("click", openModal);
closeModalButton.addEventListener("click", closeModal);
closeDetailsModal.addEventListener("click", closeDetails);

requestModal.addEventListener("click", event => {
    if (event.target === requestModal) {
        closeModal();
    }
});

detailsModal.addEventListener("click", event => {
    if (event.target === detailsModal) {
        closeDetails();
    }
});

document.addEventListener("keydown", event => {
    if (event.key === "Escape") {
        closeModal();
        closeDetails();
    }
});

requestForm.addEventListener("submit", createRequest);

statusFilter.addEventListener("change", renderRequests);
searchInput.addEventListener("input", renderRequests);

savePerformerButton.addEventListener("click", savePerformer);
saveCommentButton.addEventListener("click", saveComment);

logoutButton.addEventListener("click", logout);

async function init() {
    try {
        await loadUser();

        if (isAdmin) {
            await loadUsers();
        }

        await loadEquipment();
        await loadRequests();

        openModalButton.hidden = false;

        if (window.lucide) {
            lucide.createIcons();
        }
    } catch (error) {
        console.error(error);

        requestsList.innerHTML = `
            <div class="empty-message">
                Не удалось загрузить данные
            </div>
        `;
    }
}

init();