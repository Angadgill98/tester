import React, { useEffect, useState } from "react";
import { GetHttpAction } from "../../../../../wailsjs/go/main/App";
import {
  Tab,
  HttpAction as HttpActionType,
} from "../../../../models/application";
import { HttpClasses } from "../Dashbaord";
import "./Httpaction.css";


interface KeyValuePair {
  id: number;
  key: string;
  value: string;
}

interface HttpActionProps {
  tab: Tab;
}

const HttpAction = ({ tab }: HttpActionProps) => {
  const [action, setAction] = useState<HttpActionType | null>(null);
  const [headers, setHeaders] = useState<KeyValuePair[]>([]);
  const [query, setQuery] = useState<KeyValuePair[]>([]);
  useEffect(() => {
    let cancelled = false;
  
    const fetchAction = async () => {
      try {
        const response = await GetHttpAction(tab.TypeId);
  
        if (cancelled) return;
  
        if (!response.Success) {
          console.error(response.Error);
          setAction(null);
          return;
        }
  
        console.log("Got the HttpAction: ", response.Data);
        setAction(response.Data);
  
      } catch (error) {
        if (cancelled) return;
  
        console.error(error);
        setAction(null);
      }
    };
  
    fetchAction();
  
    return () => {
      cancelled = true;
    };
  }, [tab.TypeId]);

  useEffect(() => {
    if (!action) {
      setHeaders([]);
      setQuery([]);
      return;
    }
  
    setHeaders(
      Object.entries(action.Opts.Headers).map(([key, value], index) => ({
        id: index + 1,
        key,
        value: String(value)
      }))
    );
  
    setQuery(
      Object.entries(action.Opts.Query).map(([key, value], index) => ({
        id: index + 1,
        key,
        value: String(value)
      }))
    );
  
  }, [action]);
  let [showreq, setshow] = useState<boolean>(true);
  let [showbody, setshowbody] = useState<boolean>(false);
  let [showcookie, setshowcookie] = useState<boolean>(false);
  
  let handleReqclick = () => {
    setshow(true);
    setshowbody(false);
    setshowcookie(false);
  };
  
  let handleBodyclick = () => {
    setshowbody(true);
    setshow(false);
    setshowcookie(false);
  };
  
  let handleCookieclick = () => {
    setshowcookie(true);
    setshow(false);
    setshowbody(false);
  };

  const handleAddHeader = () => {
    setHeaders(prev => [...prev, {
      id: Date.now(),
      key: "",
      value: ""
    }]);
  };
  
  const handleAddQuery = () => {
    setQuery(prev => [...prev, {
      id: Date.now(),
      key: "",
      value: ""
    }]);
  };
  const handleHeaderChange = (id: number, field: "key" | "value", value: string) => {
    setHeaders(prev => prev.map(item => item.id === id ? { ...item, [field]: value } : item));
  };
  
  const handleQueryChange = (id: number, field: "key" | "value", value: string) => {
    setQuery(prev => prev.map(item => item.id === id ? { ...item, [field]: value } : item));
  };
 
  if (!action) return <div>Loading HTTP action...</div>;
  return (
    <div className={HttpClasses.container}>
      <div className={HttpClasses.action}>
        <div className={HttpClasses.actionInfo}>
          <h3>Action Name</h3>
          <span>{action.ActionName}</span>
        </div>

        <div className={HttpClasses.actionInfo}>
          <p>Application Name</p>
        </div>

        <div className={HttpClasses.actionInfo}>
          <p>Environment</p>
        </div>

        <button>Settings</button>
        <button>Toggle Temp Sequnce</button>
        <button>Reset temp Sequnce</button>
        <button>Execute</button>
      </div>

      <div className={HttpClasses.main}>
        <div className={HttpClasses.main_left}>
          <p>Http Options</p>

          <div className={HttpClasses.http_opts}>
            <div className={HttpClasses.http_opts_tab}>
              <button onClick={handleReqclick}>req</button>
              <button onClick={handleBodyclick}>body</button>
              <button onClick={handleCookieclick}>cookie</button>
            </div>

            {showreq && (
              <div>
                <div className={HttpClasses.http_rows_first}>
                  <div className={HttpClasses.http_opts_field}>
                    <label style={{paddingLeft:"5px",boxSizing:"border-box"}}>Method</label>
                    <select defaultValue={action.Opts.Method}>
                      <option value="GET">GET</option>
                      <option value="POST">POST</option>
                      <option value="PUT">PUT</option>
                      <option value="PATCH">PATCH</option>
                      <option value="DELETE">DELETE</option>
                      <option value="HEAD">HEAD</option>
                    </select>
                  </div>

                  <div className={HttpClasses.http_opts_field} style={{flex:1}}>
                    <label style={{paddingLeft:"5px",boxSizing:"border-box"}}>URL</label>
                    <input type="text" defaultValue={action.Opts.URL} />
                  </div>
                </div>

                <div className={HttpClasses.http_rows_second}>
                  <div className={HttpClasses.http_opts_field} style={{width:"50%"}}>
                    <div>
                      <label style={{ paddingLeft: "5px", boxSizing: "border-box" }}>Headers</label>
                      <button onClick={handleAddHeader}>Add</button>
                    </div>
                    {headers.map(header => (
                      <div key={header.id}>
                        <input
                          value={header.key}
                          placeholder="Key"
                          onChange={e => handleHeaderChange(header.id, "key", e.target.value)}
                        />
                    
                        <input
                          value={header.value}
                          placeholder="Value"
                          onChange={e => handleHeaderChange(header.id, "value", e.target.value)}
                        />
                      </div>
                    ))}
                 
                  </div>
  
                  <div className={HttpClasses.http_opts_field} style={{width:"50%"}}>
                    <div>
                      <label style={{ paddingLeft: "5px", boxSizing: "border-box" }}>Query</label>
                      <button onClick={handleAddQuery}>Add</button>
                    </div>
                    {query.map(item => (
                      <div key={item.id}>
                        <input
                          value={item.key}
                          placeholder="Key"
                          onChange={e => handleQueryChange(item.id, "key", e.target.value)}
                        />
                    
                        <input
                          value={item.value}
                          placeholder="Value"
                          onChange={e => handleQueryChange(item.id, "value", e.target.value)}
                        />
                      </div>
                    ))}
                    
                  </div>
  
                 
                </div>


                <div className={HttpClasses.http_rows_third}>
                  <div className={HttpClasses.http_opts_field}>preview url</div>

                  <div className={HttpClasses.http_opts_field}>curl req</div>
                </div>
                
              </div>
            )}

            {showbody && (
              <div>
                <label>Body</label>
                <textarea
                  defaultValue={JSON.stringify(action.Opts.Body, null, 2)}
                />
              </div>
            )}

            {showcookie && (
              <div className={HttpClasses.http_opts_field}>
                <label>Cookies</label>

                {Object.entries(action.Opts.Cookies).map(([key, value]) => (
                  <div key={key} style={{ display: "flex", gap: "10px" }}>
                    <input
                      type="text"
                      defaultValue={key}
                      placeholder="Cookie Name"
                    />
                    <input
                      type="text"
                      defaultValue={String(value)}
                      placeholder="Cookie Value"
                    />
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        <div className={HttpClasses.main_right}>
          <p>Response</p>
        </div>
      </div>

      <div>
        <p>History</p>
      </div>
    </div>
  );
};

export default HttpAction;
