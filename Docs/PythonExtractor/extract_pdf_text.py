import os
import sys
import pypdf

def extract_text_from_pdfs(directory, output_file):
    with open(output_file, 'w', encoding='utf-8') as f_out:
        for filename in os.listdir(directory):
            if filename.lower().endswith(".pdf"):
                path = os.path.join(directory, filename)
                try:
                    reader = pypdf.PdfReader(path)
                    text = ""
                    for page in reader.pages:
                        extracted = page.extract_text()
                        if extracted:
                            text += extracted + "\n"
                    f_out.write(f"--- START FILE: {filename} ---\n")
                    f_out.write(text)
                    f_out.write(f"--- END FILE: {filename} ---\n\n")
                    print(f"Processed {filename}")
                except Exception as e:
                    f_out.write(f"Error reading {filename}: {e}\n")
                    print(f"Error reading {filename}: {e}")

if __name__ == "__main__":
    if len(sys.argv) > 2:
        extract_text_from_pdfs(sys.argv[1], sys.argv[2])
    else:
        print("Usage: python extract_pdf_text.py <directory> <output_file>")
