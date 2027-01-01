const API_URL = "http://127.0.0.1:8080";

const form = document.getElementById("shorten-form");
const input = document.getElementById("url-input");
const message = document.getElementById("message");
const resultBox = document.getElementById("result-box");
const result = document.getElementById("result");
const clearBtn = document.getElementById("clear-btn");

// Clear button handler
clearBtn.addEventListener("click", () => {
  input.value = "";
  input.focus();
  message.textContent = "";
  resultBox.classList.add("hidden");
});

// Form submission handler
form.addEventListener("submit", async (e) => {
  e.preventDefault();
  message.textContent = "";
  resultBox.classList.add("hidden");

  try {
    const response = await fetch(`${API_URL}/shorten`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ url: input.value }),
    });

    if (!response.ok) {
      message.textContent = await response.text();
      return;
    }

    const data = await response.json();
    const shortUrl = `${API_URL}/${data.short_code}`;
    result.href = shortUrl;
    result.textContent = shortUrl;
    resultBox.classList.remove("hidden");
  } catch (error) {
    message.textContent = "Could not connect to the server!";
  }
});
